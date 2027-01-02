//! Bundled font bytes (ADR 0005 resolution): Inter 4.1 (upstream rsms static
//! builds) and JetBrains Mono 2.304, both SIL OFL 1.1, with licence files
//! shipping alongside in `fonts/`. Desktop consumers embed the static TTF
//! bytes exposed here (`meridian-egui`'s `install_fonts` and the render
//! crate); web surfaces serving these static faces can use the lossless WOFF2
//! copies in [`woff2`], emitted beside the TTFs by
//! `scripts/build-fonts-woff2.py`. Never substitute a stripped webfont build.

/// The UI sans family name these bytes register as.
pub const SANS: &str = "Inter";
/// The mono family name these bytes register as.
pub const MONO: &str = "JetBrains Mono";

pub const INTER_REGULAR: &[u8] = include_bytes!("../fonts/Inter-Regular.ttf");
pub const INTER_MEDIUM: &[u8] = include_bytes!("../fonts/Inter-Medium.ttf");
pub const INTER_SEMIBOLD: &[u8] = include_bytes!("../fonts/Inter-SemiBold.ttf");
pub const INTER_BOLD: &[u8] = include_bytes!("../fonts/Inter-Bold.ttf");
pub const JBM_REGULAR: &[u8] = include_bytes!("../fonts/JetBrainsMono-Regular.ttf");
pub const JBM_MEDIUM: &[u8] = include_bytes!("../fonts/JetBrainsMono-Medium.ttf");
pub const JBM_BOLD: &[u8] = include_bytes!("../fonts/JetBrainsMono-Bold.ttf");
pub const JBM_ITALIC: &[u8] = include_bytes!("../fonts/JetBrainsMono-Italic.ttf");

/// Every bundled TTF face, for bulk registration.
pub const ALL: [&[u8]; 8] = [
    INTER_REGULAR,
    INTER_MEDIUM,
    INTER_SEMIBOLD,
    INTER_BOLD,
    JBM_REGULAR,
    JBM_MEDIUM,
    JBM_BOLD,
    JBM_ITALIC,
];

/// Lossless WOFF2 copies of the same eight bundled faces, emitted beside the
/// TTF files in `fonts/` for web surfaces.
///
/// Order matches [`ALL`]: each entry in [`woff2::ALL`] is the WOFF2 encoding
/// of the corresponding TTF, preserving every glyph, metric, and OpenType
/// table.
pub mod woff2 {
    pub const INTER_REGULAR: &[u8] = include_bytes!("../fonts/Inter-Regular.woff2");
    pub const INTER_MEDIUM: &[u8] = include_bytes!("../fonts/Inter-Medium.woff2");
    pub const INTER_SEMIBOLD: &[u8] = include_bytes!("../fonts/Inter-SemiBold.woff2");
    pub const INTER_BOLD: &[u8] = include_bytes!("../fonts/Inter-Bold.woff2");
    pub const JBM_REGULAR: &[u8] = include_bytes!("../fonts/JetBrainsMono-Regular.woff2");
    pub const JBM_MEDIUM: &[u8] = include_bytes!("../fonts/JetBrainsMono-Medium.woff2");
    pub const JBM_BOLD: &[u8] = include_bytes!("../fonts/JetBrainsMono-Bold.woff2");
    pub const JBM_ITALIC: &[u8] = include_bytes!("../fonts/JetBrainsMono-Italic.woff2");

    /// Every bundled WOFF2 face, in the same order as [`super::ALL`].
    pub const ALL: [&[u8]; 8] = [
        INTER_REGULAR,
        INTER_MEDIUM,
        INTER_SEMIBOLD,
        INTER_BOLD,
        JBM_REGULAR,
        JBM_MEDIUM,
        JBM_BOLD,
        JBM_ITALIC,
    ];
}
