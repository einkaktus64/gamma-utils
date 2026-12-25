//! The Gamma Utils HUD tag: a small indicator in the bottom-right corner while
//! a world is visible, showing the current brightness and fullbright state.
//!
//! The status line is rebuilt only when its displayed value or the fullbright
//! flag changes, so the per-frame HUD path allocates nothing. `Corners::place`
//! stacks the tag below whatever else the corner holds, so it never overlaps
//! other overlays.

use mod_api::{Corner, Corners, DrawContext};

use crate::state::ModState;

/// White text with a shadow: the same readability vanilla HUD text has.
const COLOR: u32 = 0xFFFF_FFFF;
/// One row of GUI text, in GUI pixels (vanilla's font is nine pixels tall).
const ROW: f32 = 9.0;
/// The tag's fixed title row.
const TITLE: &str = "Gamma Utils";

/// Draw the Gamma Utils tag into the bottom-right corner. The caller has
/// already checked that the corner is free.
pub fn draw(st: &mut ModState, draw: &mut dyn DrawContext, corners: &mut Corners) {
    let line = st.hud_status_line();
    let width = draw.text_width(TITLE).max(draw.text_width(line));
    let (x, y) = corners.place(Corner::BottomRight, width, ROW * 2.0);
    draw.text(TITLE, [x, y], COLOR, true);
    draw.text(line, [x, y + ROW], COLOR, true);
}
