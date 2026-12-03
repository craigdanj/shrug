//! # egui_audio
//!
//! Skinnable egui widgets for audio applications, plugins and DAWs.
//!
//! The library depends on `egui` only. Every widget reads its look from a [`Skin`]
//! stored in the egui context, so one call restyles the whole UI:
//!
//! ```no_run
//! # let ctx = egui::Context::default();
//! egui_audio::Skin::skeuomorphic().install(&ctx); // default
//! egui_audio::Skin::flat().install(&ctx);         // alternate built-in skin
//! ```
//!
//! If no skin is installed, [`Skin::skeuomorphic`] is used.

pub mod icons;
pub mod input;
pub mod paint;
pub mod skin;
pub mod widgets;

pub use icons::Icon;
pub use skin::{Accent, AccentSet, Skin, SurfaceKind};
pub use widgets::*;
