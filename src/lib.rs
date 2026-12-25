//! Gamma Utils: adjusts the game's brightness/gamma with fullbright support
//! and an on-screen display.
//!
//! ## How it works (verified against the pinned Horizon client)
//!
//! The mod adjusts the client's graphics brightness (`Options.gamma`, 0 to 1)
//! through [`ClientHost::set_client_option`] with [`ClientOption::Brightness`],
//! and toggles Horizon's extra fullbright mode through
//! [`ClientHost::set_fullbright`]. Both are applied at client setup so the next
//! frame draws the new brightness. The player never moves and no packets are
//! sent — this is purely a client-side video setting, and it does nothing a
//! server can see.
//!
//! While active:
//! - The brightness setting scales the world's gamma. 0.0 is dark, 1.0 is
//!   vanilla, and values above 1.0 brighten the world beyond vanilla (up to the
//!   slider's max).
//! - Fullbright (Horizon's extra) draws the world at full light regardless of
//!   block light, unless the server holds it off.
//! - An on-screen tag shows the current brightness and fullbright state.
//!
//! ## Layout
//! - [`config`] — every constant: setting keys/defaults/ranges, key names.
//! - [`state`] — the runtime state and the per-tick logic.
//! - [`hud`] — the on-screen brightness/fullbright indicator.
//! - This file — the [`Hooks`] implementation wiring host events to the above.
//!
//! All state lives in one [`Mutex`]: hooks take `&self`, tick and render never
//! nest, so the lock is never contended or held across hooks.

mod config;
mod hud;
mod state;

use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::{
    ClientHost, ClientOption, ClientOptionValue, ClientSetupEvent, ClientTickPreEvent, Corner,
    Hooks, KeyConflictContext, KeyRegistration, Registrar, RegistrationContext, RenderGuiPostEvent,
    SettingSpec,
};
use mod_api::{
    ClientLevelLoadEvent, ClientLevelUnloadEvent, ClientPlayerCloneEvent,
    ClientPlayerLoggingInEvent, ClientPlayerLoggingOutEvent,
};

use crate::config::*;
use crate::state::ModState;

/// The mod's state: one [`Mutex`] (see the module docs).
#[derive(Default)]
struct GammaUtils {
    state: Mutex<ModState>,
}

/// Lock the mod's state, recovering from a poisoned lock: the state holds no
/// invariants beyond itself, so a panic elsewhere must not wedge the mod.
fn lock(state: &Mutex<ModState>) -> MutexGuard<'_, ModState> {
    state.lock().unwrap_or_else(PoisonError::into_inner)
}

#[mod_api::horizon_mod]
impl Hooks for GammaUtils {
    /// Declare the settings (Options > Mod Settings > Gamma Utils) and the
    /// toggle key binding (Options > Controls). Labels and tooltips are
    /// translation keys; the English text is installed in [`client_setup`].
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        let _ = r.register_setting(
            SettingSpec::range(
                SETTING_BRIGHTNESS,
                SETTING_BRIGHTNESS_LABEL,
                SETTING_BRIGHTNESS_MIN,
                SETTING_BRIGHTNESS_MAX,
                SETTING_BRIGHTNESS_STEP,
                SETTING_BRIGHTNESS_DEFAULT,
            )
            .tooltip(SETTING_BRIGHTNESS_TOOLTIP),
        );
        let _ = r.register_setting(
            SettingSpec::toggle(
                SETTING_FULLBRIGHT,
                SETTING_FULLBRIGHT_LABEL,
                SETTING_FULLBRIGHT_DEFAULT,
            )
            .tooltip(SETTING_FULLBRIGHT_TOOLTIP),
        );

        // The toggle key, in Options > Controls. `InGame` keeps the binding
        // inert while any screen is open, so it never fires while typing in
        // chat or a text field.
        r.register_key_mapping(
            KeyRegistration::new(KEY_ID, KEY_DEFAULT)
                .label(KEY_LABEL)
                .context(KeyConflictContext::InGame),
        );
    }

    /// Install the mod's English strings for its labels, tooltips and key.
    ///
    /// Runtime translation entries overlay resource-pack values and survive
    /// language switches, falling back to these for other languages.
    fn client_setup(&self, host: &mut dyn ClientHost, _event: &mut ClientSetupEvent) {
        let entries = [
            (KEY_LABEL.to_string(), KEY_LABEL_EN.to_string()),
            (
                SETTING_BRIGHTNESS_LABEL.to_string(),
                SETTING_BRIGHTNESS_LABEL_EN.to_string(),
            ),
            (
                SETTING_BRIGHTNESS_TOOLTIP.to_string(),
                SETTING_BRIGHTNESS_TOOLTIP_EN.to_string(),
            ),
            (
                SETTING_FULLBRIGHT_LABEL.to_string(),
                SETTING_FULLBRIGHT_LABEL_EN.to_string(),
            ),
            (
                SETTING_FULLBRIGHT_TOOLTIP.to_string(),
                SETTING_FULLBRIGHT_TOOLTIP_EN.to_string(),
            ),
        ];
        let _ = host.set_translations(TRANSLATION_CODE, &entries);

        // Apply the brightness and fullbright settings now so the next frame
        // draws them. `set_client_option` validates range/choice and returns an
        // error if refused; we ignore it and keep the previous value.
        let st = lock(&self.state);
        let brightness = st.brightness;
        let fullbright = st.fullbright;
        drop(st);
        let _ = host.set_client_option(
            ClientOption::Brightness,
            ClientOptionValue::Float(brightness),
        );
        let _ = host.set_fullbright(fullbright);
    }

    /// The gamma mod's heartbeat, once per client tick: refresh the settings
    /// and watch the toggle binding for an edge to flip fullbright.
    ///
    /// The toggle is polled rather than hooked: `is_down` on the registered
    /// binding respects the player's rebind, and the `InGame` conflict context
    /// keeps it inert in screens. Edge detection (up -> down) means one press
    /// flips fullbright on or off, never twice.
    fn client_tick_pre(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPreEvent) {
        let mut st = lock(&self.state);
        st.refresh_settings(host);
        let down = host.is_down(MOD_ID, KEY_ID);
        st.handle_toggle(host, down);
    }

    /// Draw the on-screen indicator: brightness value and fullbright state in
    /// the bottom-right corner while a world is visible. Skipped when F3 or
    /// another overlay already occupies that corner.
    fn render_gui_post(&self, host: &dyn ClientHost, event: &mut RenderGuiPostEvent<'_>) {
        let mut st = lock(&self.state);
        if host.native_corner_shown(Corner::BottomRight) {
            return;
        }
        hud::draw(&mut st, event.draw, event.corners);
    }

    /// A new client level is loading: refresh settings so brightness is
    /// re-applied for the new world. Gamma never auto-enables here.
    fn client_level_load(&self, host: &mut dyn ClientHost, _event: &mut ClientLevelLoadEvent<'_>) {
        let mut st = lock(&self.state);
        st.refresh_settings(host);
        let brightness = st.brightness;
        let fullbright = st.fullbright;
        drop(st);
        let _ = host.set_client_option(
            ClientOption::Brightness,
            ClientOptionValue::Float(brightness),
        );
        let _ = host.set_fullbright(fullbright);
    }

    /// The client level is unloading (disconnect, quit): nothing to reset —
    /// brightness is a client preference that persists across worlds.
    fn client_level_unload(
        &self,
        _host: &mut dyn ClientHost,
        _event: &mut ClientLevelUnloadEvent<'_>,
    ) {
    }

    /// The player entity was cloned — respawn, dimension change or rejoin.
    /// Re-apply brightness for the new context.
    fn client_player_clone(&self, host: &mut dyn ClientHost, _event: &mut ClientPlayerCloneEvent) {
        let mut st = lock(&self.state);
        st.refresh_settings(host);
        let brightness = st.brightness;
        let fullbright = st.fullbright;
        drop(st);
        let _ = host.set_client_option(
            ClientOption::Brightness,
            ClientOptionValue::Float(brightness),
        );
        let _ = host.set_fullbright(fullbright);
    }

    /// A player logged in: defensive reset of the fullbright toggle state so a
    /// reconnect doesn't carry a stale toggle edge.
    fn client_player_logging_in(
        &self,
        _host: &mut dyn ClientHost,
        _event: &mut ClientPlayerLoggingInEvent,
    ) {
        lock(&self.state).key_was_down = false;
    }

    /// The player logged out: nothing to clean up — brightness is client-side.
    fn client_player_logging_out(
        &self,
        _host: &mut dyn ClientHost,
        _event: &mut ClientPlayerLoggingOutEvent,
    ) {
    }
}
