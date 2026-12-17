//! The Share Tech Mono typeface, embedded.
//!
//! The bundled variants ship as [`EmbeddedFont`] entries,
//! feature-gated per variant so a binary only carries the weights
//! it declares - plus `all` for the whole set [`SHARE_TECH_MONO`].
//! The font is OFL-licensed (`assets/FONT-LICENSE.txt`), upstream
//! at <https://fonts.google.com/specimen/Share+Tech+Mono>.

pub use smearor_commons_font::EmbeddedFont;
pub use smearor_commons_font::EmbeddedFonts;

/// `ShareTechMono-Regular.ttf`.
#[cfg(feature = "regular")]
pub const SHARE_TECH_MONO_REGULAR: EmbeddedFont = EmbeddedFont {
    name: "ShareTechMono-Regular.ttf",
    bytes: include_bytes!("../assets/ShareTechMono-Regular.ttf"),
};

/// The bundled Share Tech Mono set.
#[cfg(feature = "all")]
pub const SHARE_TECH_MONO: EmbeddedFonts = EmbeddedFonts::new(&[SHARE_TECH_MONO_REGULAR]);
