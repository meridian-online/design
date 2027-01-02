//! Meridian design tokens.
//!
//! The single definition point for how Meridian looks: colours, type ramp,
//! spacing, and chart palettes, as plain `Copy` data with no framework types
//! (ADR 0003). Consumers:
//!
//! - the web takes the emitted `tokens.css` ([`emit::tokens_css`]), pinned by
//!   a conformance test;
//! - the desktop app consumes tokens through the egui adapter, a sibling
//!   crate that reads the token values directly;
//! - that adapter is a thin emitter that lives in this repo — a host change
//!   re-translates the adapter, not the system (ADR 0003; ADR 0011 for the
//!   egui adapter).
//!
//! Colours are designed in OKLCH and stored as their sRGB conversion so no
//! consumer needs colour-space maths (ADR 0008). The crate carries the full
//! palette — neutral, accent and semantic scales, the categorical chart set,
//! and the sequential and diverging ramps — alongside the type ramp, the box
//! model, and the brand signature.
//!
//! The crate is layered:
//!
//! - **raw** — [`scales`] (12-step ramps), [`viz`] (chart palettes), [`chrome`]
//!   (the ink/overlay tokens the renderer reads);
//! - **geometry** — [`spacing`], [`radius`], [`control`], [`focus`],
//!   [`elevation`], [`motion`], [`input_widgets`]: the box model, stated once;
//! - **semantic** — [`semantic`](mod@semantic): what a colour is *for*, framework-neutral,
//!   with an instantiated [`StateSet`] per interaction role;
//! - **contract** — [`a11y`]: role and keyboard intent, the half of a component
//!   spec that colour tokens cannot carry;
//! - **emitters** — [`emit`], each pinned byte-for-byte. Most have a consuming
//!   repository; [`emit::tokens_md`] is the exception, a reference sheet whose
//!   reader is a person, generated so that it cannot drift from the artefact
//!   the web actually takes.
//!
//! Reach for the semantic layer first; drop to a raw scale only when the thing
//! being coloured genuinely has no semantic name yet.

pub mod a11y;
pub mod brand;
pub mod chrome;
pub mod colour;
pub mod control;
pub mod elevation;
pub mod emit;
pub mod focus;
pub mod fonts;
pub mod input_widgets;
pub mod marks;
pub mod motion;
pub mod radius;
pub mod scales;
pub mod semantic;
pub mod spacing;
pub mod typography;
pub mod validate;
pub mod viz;

pub use colour::{Rgba, StateSet};
pub use elevation::Elevation;
pub use semantic::{semantic, Role, Semantic};

/// Cobalt — the Meridian interactive accent, `#2563eb` (ADR 0004, 2027-01-02
/// update). Reserved for interactive, focus, and selection states; chrome stays
/// crisp neutral and canvas colour belongs to data.
pub const COBALT: Rgba = Rgba::from_u8(0x25, 0x63, 0xeb, 0xff);

/// Temporary compatibility alias for [`COBALT`] while downstream desktop
/// callers migrate to Cobalt and semantic accent tokens.
pub const MARITIME: Rgba = COBALT;
