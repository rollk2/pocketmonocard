//! Monocard's window compiled to Rust: `crates/mono-ui/ui/app.slint`, a
//! root of its own over Greycard's panels and sheets (§753). Its `App`
//! has the properties, callbacks, and functions greycard-slint's has, so
//! greycard-ui drives either: the `mono-window` feature picks this one.

slint::include_modules!();

/// The window's root as text, for the editor's tests that read the key
/// handler out of it.
pub const APP_SLINT: &str = include_str!("../../mono-ui/ui/app.slint");

/// Greycard's `panel/mask.slint`, which this window shows too.
pub const MASK_SLINT: &str = include_str!("../../greycard-slint/ui/panel/mask.slint");

/// The folder of Greycard's panels, which this window is built on.
pub const PANEL_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../greycard-slint/ui/panel");
