//! Values ported from android/src/main/java/app/streamforge/ui/CastDooPalette.kt.
//! Keep these values as the single Rust source of truth; do not invent a second theme.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

pub const INK: Rgb = Rgb(0x23, 0x24, 0x2C);
pub const SURFACE: Rgb = Rgb(0xF0, 0xF5, 0xFC);
pub const SURFACE_RAISED: Rgb = Rgb(0xDC, 0xE9, 0xF8);
pub const SURFACE_HIGHEST: Rgb = Rgb(0xCF, 0xDF, 0xF2);
pub const ACCENT: Rgb = Rgb(0x24, 0x6F, 0xE5);
pub const ACCENT_ALT: Rgb = Rgb(0x17, 0x63, 0xC6);
pub const ACCENT_PINK: Rgb = Rgb(0xD9, 0x6A, 0x9D);
pub const TEXT: Rgb = Rgb(0x1E, 0x1F, 0x27);
pub const MUTED: Rgb = Rgb(0x53, 0x56, 0x6A);
pub const RULE: Rgb = Rgb(0xBD, 0xCE, 0xE3);
pub const SUCCESS: Rgb = Rgb(0x1F, 0x71, 0x57);
pub const SUCCESS_SURFACE: Rgb = Rgb(0xDD, 0xEF, 0xE6);
pub const WARNING: Rgb = Rgb(0x93, 0x55, 0x1F);
pub const WARNING_SURFACE: Rgb = Rgb(0xF8, 0xE9, 0xD8);
pub const DANGER: Rgb = Rgb(0xB0, 0x38, 0x4A);
pub const DANGER_SURFACE: Rgb = Rgb(0xF7, 0xE3, 0xE8);
pub const FOCUS: Rgb = Rgb(0x1D, 0x65, 0xD8);
pub const LIGHT_BACKGROUND: Rgb = Rgb(0xE0, 0xEA, 0xF7);
pub const LIGHT_SURFACE: Rgb = Rgb(0xF0, 0xF5, 0xFC);
pub const LIGHT_SURFACE_RAISED: Rgb = Rgb(0xDC, 0xE9, 0xF8);
pub const LIGHT_TEXT: Rgb = Rgb(0x1E, 0x1F, 0x27);
pub const LIGHT_MUTED: Rgb = Rgb(0x53, 0x56, 0x6A);
pub const LIGHT_RULE: Rgb = Rgb(0xBD, 0xCE, 0xE3);
pub const LAVENDER_TINT: Rgb = Rgb(0xE6, 0xE1, 0xF7);
pub const MINT_TINT: Rgb = Rgb(0xDC, 0xEE, 0xE6);
pub const PEACH_TINT: Rgb = Rgb(0xF8, 0xEA, 0xDF);
pub const BLUE_TINT: Rgb = Rgb(0xD0, 0xE3, 0xFC);
pub const PINK_TINT: Rgb = Rgb(0xF6, 0xE4, 0xED);
pub const GLOW_BLUE: Rgb = Rgb(0x43, 0x8F, 0xEF);
pub const GLOW_PINK: Rgb = Rgb(0xE8, 0x8C, 0xB4);
pub const GLOW_LILAC: Rgb = Rgb(0x8D, 0xAE, 0xF0);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn palette_matches_castdoo_brand_basics() {
        assert_eq!(LIGHT_BACKGROUND, Rgb(0xE0,0xEA,0xF7));
        assert_eq!(ACCENT, Rgb(0x24,0x6F,0xE5));
        assert_eq!(DANGER, Rgb(0xB0,0x38,0x4A));
    }
}
