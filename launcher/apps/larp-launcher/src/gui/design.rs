use larp_ui::theme::{Rgba, vd};

pub(super) const WHITE: Rgba = Rgba::hex(0xfafafc);
pub(super) const SUB: Rgba = Rgba::hex(0xb8c0d0);
pub(super) const MUTED: Rgba = Rgba::hex(0x7c869c);
pub(super) const SLIDER_TRACK: Rgba = Rgba::hex(0x3a4154);
pub(super) const MOD_ON: Rgba = Rgba::hex(0x38bdf8);
pub(super) const MOD_TAG: Rgba = Rgba::hex(0x93c5fd);
pub(super) const CYAN: Rgba = Rgba::hex(0x38bdf8);
pub(super) const GREEN: Rgba = Rgba::hex(0x34d399);
pub(super) const PINK: Rgba = Rgba::hex(0xfb7185);
pub(super) const AMBER: Rgba = Rgba::hex(0xfbbf24);
pub(super) const DARK: Rgba = Rgba::hex(0x090a0d);

pub(super) const BASE: Rgba = Rgba::hex(0x090a0d);
pub(super) const PANEL: Rgba = Rgba::hex(0x12141b);
pub(super) const RAISED: Rgba = Rgba::hex(0x1a1d26);
pub(super) const HOVER: Rgba = Rgba::hex(0x242938);
pub(super) const LINE: Rgba = Rgba::hex(0x2c3244);
pub(super) const SELECTED: Rgba = Rgba::hex(0x112532);
pub(super) const INFO: Rgba = Rgba::hex(0x112230);
pub(super) const CAUTION: Rgba = Rgba::hex(0x2a2212);
pub(super) const ALERT: Rgba = Rgba::hex(0x2e141c);

pub(super) const DISABLED_FILL: Rgba = Rgba::hex(0x101218);
pub(super) const DISABLED_LINE: Rgba = Rgba::hex(0x202430);
pub(super) const DISABLED_TEXT: Rgba = Rgba::hex(0x646d82);

pub(super) const BRONZE: Rgba = Rgba::hex(0xd99b66);
pub(super) const SILVER: Rgba = Rgba::hex(0xd4dce8);
pub(super) const GOLD: Rgba = Rgba::hex(0xffcf5c);

// Liquid Chrome gradient for PLAY button and FM badge
pub(super) const GRAD: [Rgba; 3] = [Rgba::hex(0xffffff), Rgba::hex(0xdce6f2), Rgba::hex(0x94a3b8)];

pub(super) const RADIUS_SM: f32 = 8.;
pub(super) const RADIUS_MD: f32 = 12.;
pub(super) const RADIUS_LG: f32 = 16.;
pub(super) const ROUND: f32 = vd::RADIUS_PILL;

pub(super) const BTN_SM: f32 = 30.;
pub(super) const BTN_MD: f32 = 40.;
pub(super) const BTN_LG: f32 = 56.;

pub(super) const MODS_ROW_H: f32 = 60.;
pub(super) const MODS_ROW_STRIDE: f32 = MODS_ROW_H + 5.;
pub(super) const TOOL_TILE_H: f32 = 68.;
pub(super) const TOOL_ROW_H: f32 = 44.;
pub(super) const SETUP_DETAIL_H: f32 = 104.;
pub(super) const SETUP_CHECK_H: f32 = 70.;
pub(super) const SCROLL_FADE_H: f32 = 20.;
pub(super) const SCROLL_THUMB_MIN: f32 = 24.;
pub(super) const SLIDER_RING: f32 = 26.;
pub(super) const SCROLL_WIDTH: f32 = 5.;
pub(super) const TOAST_GAP: f32 = 20.;
pub(super) const HEADER_H: f32 = 80.;

pub(super) fn button_radius(height: f32) -> f32 {
    if height <= 34. { RADIUS_SM } else { RADIUS_MD }
}

pub(super) mod font {
    use larp_ui::theme::TypeToken;

    const fn token(size: f32, line: f32) -> TypeToken {
        TypeToken {
            size,
            line,
            semibold: true,
        }
    }

    pub(crate) const DISPLAY: TypeToken = token(44., 56.);
    pub(crate) const TITLE: TypeToken = token(28., 36.);
    pub(crate) const HEADING: TypeToken = token(20., 28.);
    pub(crate) const BODY: TypeToken = token(17.5, 24.);
    pub(crate) const LABEL: TypeToken = token(16., 22.);
    pub(crate) const CAPTION: TypeToken = token(14.5, 20.);

    pub(crate) const BODY_REG: TypeToken = TypeToken {
        size: 16.5,
        semibold: false,
        ..BODY
    };
    pub(crate) const LABEL_REG: TypeToken = TypeToken {
        size: 15.,
        semibold: false,
        ..LABEL
    };
    pub(crate) const CAPTION_REG: TypeToken = TypeToken {
        semibold: false,
        ..CAPTION
    };
}
