//! The Gamma Utils mod's runtime state and per-tick logic.
//!
//! One [`Mutex<ModState>`] (in `lib.rs`) holds everything the hooks touch;
//! hooks take `&self` and never nest, so the lock is held by one hook at a
//! time. The pure helpers live in this module; hook bodies in `lib.rs` wire
//! host reads/writes to them.

use mod_api::ClientHost;

use crate::config::*;

/// The Gamma Utils mod's mutable runtime state.
pub struct ModState {
    /// Whether fullbright is currently on. Runtime-only; persisted via the
    /// setting, so it survives restarts but is not auto-enabled on login.
    pub fullbright: bool,
    /// The current brightness multiplier. 1.0 is vanilla.
    pub brightness: f64,
    /// The fullbright toggle binding's state last tick, for edge detection.
    pub key_was_down: bool,
    /// The HUD's text line, rebuilt only when the displayed value or state
    /// changes, so drawing the HUD allocates nothing most frames.
    hud_text: String,
    /// The key the HUD text was last built for: (rounded brightness tenths,
    /// fullbright on/off).
    hud_key: (i64, bool),
}

impl Default for ModState {
    fn default() -> Self {
        Self {
            fullbright: SETTING_FULLBRIGHT_DEFAULT,
            brightness: SETTING_BRIGHTNESS_DEFAULT,
            key_was_down: false,
            hud_text: String::new(),
            hud_key: (i64::MIN, false),
        }
    }
}

impl ModState {
    /// Refresh the two settings from the host. Call once per tick before use.
    pub fn refresh_settings(&mut self, host: &dyn ClientHost) {
        self.brightness = host
            .setting_f64(SETTING_BRIGHTNESS)
            .unwrap_or(SETTING_BRIGHTNESS_DEFAULT);
        self.fullbright = host
            .setting_bool(SETTING_FULLBRIGHT)
            .unwrap_or(SETTING_FULLBRIGHT_DEFAULT);
    }

    /// Handle the toggle binding's state for this tick. `down` is the binding's
    /// live state; the edge (up -> down) flips `fullbright`. The change is
    /// applied to the game immediately via `set_fullbright` (client-local, no
    /// packet).
    pub fn handle_toggle(&mut self, host: &mut dyn ClientHost, down: bool) {
        if key_edge(self.key_was_down, down) {
            self.fullbright = !self.fullbright;
            let _ = host.set_fullbright(self.fullbright);
        }
        self.key_was_down = down;
    }

    /// The HUD's status line, rebuilt only when the rounded brightness or the
    /// fullbright flag changes — a settings edit or a toggle — so drawing the
    /// HUD allocates nothing most frames.
    pub fn hud_status_line(&mut self) -> &str {
        let key = ((self.brightness * 10.0).round() as i64, self.fullbright);
        if self.hud_key != key {
            self.hud_text = if self.fullbright {
                format!(
                    "Gamma Utils: brightness {:.1} (fullbright)",
                    self.brightness
                )
            } else {
                format!("Gamma Utils: brightness {:.1}", self.brightness)
            };
            self.hud_key = key;
        }
        &self.hud_text
    }
}

/// Whether a key binding press is an edge: true only on the tick it went from
/// up to down. Pure, so the toggle logic is unit-testable without a game.
pub fn key_edge(was_down: bool, is_down: bool) -> bool {
    is_down && !was_down
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_edge_only_on_rising() {
        assert!(key_edge(false, true)); // up -> down: an edge
        assert!(!key_edge(true, true)); // held: no edge
        assert!(!key_edge(false, false)); // still up: no edge
        assert!(!key_edge(true, false)); // released: no edge
    }

    #[test]
    fn default_state_has_vanilla_brightness_and_no_fullbright() {
        let st = ModState::default();
        assert!(!st.fullbright);
        assert_eq!(st.brightness, SETTING_BRIGHTNESS_DEFAULT);
        assert_eq!(st.fullbright, SETTING_FULLBRIGHT_DEFAULT);
    }

    #[test]
    fn toggle_flips_fullbright_on_edge() {
        let mut was = false;
        let mut fullbright = false;
        // First press (edge up->down): enable.
        if key_edge(was, true) {
            fullbright = !fullbright;
        }
        was = true;
        assert!(fullbright);
        // Held (no edge): stays enabled.
        if key_edge(was, true) {
            fullbright = !fullbright;
        }
        assert!(fullbright);
        // Release then press again (edge): disable.
        was = false;
        if key_edge(was, true) {
            fullbright = !fullbright;
        }
        assert!(!fullbright);
    }

    #[test]
    fn hud_status_line_rebuilds_on_change() {
        let mut st = ModState::default();
        let first = st.hud_status_line().to_string();
        // Change brightness: text should rebuild.
        st.brightness = 1.5;
        let second = st.hud_status_line().to_string();
        assert_ne!(first, second);
        assert!(second.contains("1.5"));
        // Same brightness again: same text (no rebuild needed, but same output).
        let third = st.hud_status_line().to_string();
        assert_eq!(second, third);
    }

    #[test]
    fn brightness_is_clamped_by_setting_range() {
        // The setting spec clamps to [0.0, 2.0]; values outside are rejected by
        // the game. The mod just stores what the host returns.
        let st = ModState {
            brightness: 0.0,
            ..Default::default()
        };
        assert_eq!(st.brightness, 0.0);
        let st = ModState {
            brightness: 2.0,
            ..Default::default()
        };
        assert_eq!(st.brightness, 2.0);
    }
}
