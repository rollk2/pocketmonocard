//! What the app's gallery asks of a raw without opening it (§5010): whether
//! it is a monochrome sensor's, from its header alone, and its thumbnail,
//! from the camera's own preview.
//!
//! Copyright (C) 2026 rollk2. GPL-3.0-or-later.

use std::path::Path;

use crate::{EngineError, Picture};

/// Whether the DNG at `path` is a monochrome sensor's; none where its
/// header does not say or does not read. The header alone is read.
#[uniffi::export]
pub fn is_monochrome(path: String) -> Option<bool> {
    greycard_core::decode::dng_monochrome(Path::new(&path))
}

/// The raw at `path` at `size` on its long edge, in grey: the camera's
/// preview, turned as it says, else a quick demosaic. Four bytes a pixel.
#[uniffi::export]
pub fn thumbnail(path: String, size: u32) -> Result<Picture, EngineError> {
    let started = std::time::Instant::now();
    let (width, height, rgb) = greycard_engine::worker::thumbnail(Path::new(&path), size)?;
    Ok(Picture {
        width,
        height,
        rgba: crate::rgba(&rgb),
        seconds: started.elapsed().as_secs_f64(),
        exact: false,
        loupe: false,
        on_view: false,
        zoomed: false,
        canvas: Vec::new(),
        canvas_level: 0.0,
    })
}
