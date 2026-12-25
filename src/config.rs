//! Constants and identities for the Gamma Utils mod.
//!
//! Every value here is fixed at compile time (or is a setting default) so the
//! mod's behavior is predictable and unit-testable without a running game.
//! Brightness is applied through [`mod_api::ClientHost::set_client_option`]
//! with [`mod_api::ClientOption::Brightness`], and fullbright through
//! [`mod_api::ClientHost::set_fullbright`].

/// The mod's unique identifier (matches the `id` in `horizon-mod.toml`).
pub const MOD_ID: &str = "gamma_utils";

// --- Settings (Options > Mod Settings > Gamma Utils) ----------------------

/// Brightness/gamma multiplier, 0.0 to 2.0. 1.0 is vanilla; 0.0 is dark;
/// values above 1.0 brighten the world beyond vanilla.
pub const SETTING_BRIGHTNESS: &str = "brightness";
pub const SETTING_BRIGHTNESS_DEFAULT: f64 = 1.0;
pub const SETTING_BRIGHTNESS_MIN: f64 = 0.0;
pub const SETTING_BRIGHTNESS_MAX: f64 = 2.0;
pub const SETTING_BRIGHTNESS_STEP: f64 = 0.05;
pub const SETTING_BRIGHTNESS_LABEL: &str = "gamma_utils.settings.brightness";
pub const SETTING_BRIGHTNESS_LABEL_EN: &str = "Brightness";
pub const SETTING_BRIGHTNESS_TOOLTIP: &str = "gamma_utils.settings.brightness.tooltip";
pub const SETTING_BRIGHTNESS_TOOLTIP_EN: &str =
    "World brightness multiplier. 1.0 is vanilla, 0.0 is dark, above 1.0 brightens.";

/// Horizon's fullbright extra: draw the world at full light regardless of
/// block light (unless the server holds it off).
pub const SETTING_FULLBRIGHT: &str = "fullbright";
pub const SETTING_FULLBRIGHT_DEFAULT: bool = false;
pub const SETTING_FULLBRIGHT_LABEL: &str = "gamma_utils.settings.fullbright";
pub const SETTING_FULLBRIGHT_LABEL_EN: &str = "Fullbright";
pub const SETTING_FULLBRIGHT_TOOLTIP: &str = "gamma_utils.settings.fullbright.tooltip";
pub const SETTING_FULLBRIGHT_TOOLTIP_EN: &str =
    "Draw the world at full light regardless of block light.";

// --- Toggle keybinding (Options > Controls > Gamma Utils) -----------------

/// The key binding identifier registered in Options > Controls.
pub const KEY_ID: &str = "toggle";
/// The default key binding (F7).
pub const KEY_DEFAULT: &str = "key.keyboard.f7";
/// The label shown in the Controls menu (a translation key).
pub const KEY_LABEL: &str = "gamma_utils.key.toggle";
/// The English text for the key label.
pub const KEY_LABEL_EN: &str = "Toggle fullbright";
/// The translation code runtime strings are installed under.
pub const TRANSLATION_CODE: &str = "en_us";
