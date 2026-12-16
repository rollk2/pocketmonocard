//! The loupe: a region of the frame at full size, developed alone, for the
//! detail tools on a phone (§5005). The whole frame's develop with a
//! denoise takes 12 to 25 s on a phone; the region's, a second or two.
//!
//! The region is the frame with its `crop` narrowed before the develop,
//! so every step runs on it alone. It is the whole develop's but for
//! what the develop measures over the whole plane: the denoise's count
//! of wavelet scales and its variance by scale, so the two part by about
//! half a level on average.
//!
//! Copyright (C) 2026 rollk2. GPL-3.0-or-later.

use greycard_core::RawFrame;
use greycard_core::raw::{Orientation, Rect};

/// The side of the region shown, in sensor pixels: about the phone's
/// width at 1:1.
pub const SIDE: usize = 1024;
/// What is developed round the region and cut off after, so its edges
/// see what is beyond them.
pub const MARGIN: usize = 64;

/// A point of the picture as it is shown (turned, cut to the camera's
/// frame), in fractions of its width and height, 0 to 1.
#[derive(uniffi::Record, Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

/// `p` on the picture before the orientation turns it.
pub fn unturned(p: Point, o: Orientation) -> Point {
    let Point { x, y } = p;
    let (x, y) = match o {
        Orientation::Normal => (x, y),
        Orientation::FlipHorizontal => (1.0 - x, y),
        Orientation::Rotate180 => (1.0 - x, 1.0 - y),
        Orientation::FlipVertical => (x, 1.0 - y),
        Orientation::Transpose => (y, x),
        Orientation::Rotate90 => (y, 1.0 - x),
        Orientation::Transverse => (1.0 - y, 1.0 - x),
        Orientation::Rotate270 => (1.0 - y, x),
    };
    Point { x, y }
}

/// The frame's active area: its crop, or the whole sensor.
pub fn area(frame: &RawFrame) -> Rect {
    frame.crop.unwrap_or(Rect {
        x: 0,
        y: 0,
        width: frame.width,
        height: frame.height,
    })
}

/// The sensor rectangle the loupe at `p` develops: [`SIDE`] and its
/// [`MARGIN`] about the point, held inside the active area.
pub fn region(frame: &RawFrame, p: Point) -> Rect {
    let area = area(frame);
    let p = unturned(p, frame.orientation);
    // The shown picture is the camera's frame where the file has one.
    let [fx, fy, fw, fh] = frame
        .shot
        .camera_frame
        .as_ref()
        .map_or([0.0, 0.0, 1.0, 1.0], |c| c.fractions());
    let (u, v) = (fx + p.x.clamp(0.0, 1.0) * fw, fy + p.y.clamp(0.0, 1.0) * fh);
    let side = (SIDE + 2 * MARGIN).min(area.width).min(area.height);
    let place = |start: usize, len: usize, at: f32| {
        let centre = start as f32 + at * len as f32;
        let first = (centre - side as f32 / 2.0).round().max(start as f32) as usize;
        first.min(start + len - side)
    };
    Rect {
        x: place(area.x, area.width, u),
        y: place(area.y, area.height, v),
        width: side,
        height: side,
    }
}

/// `frame` narrowed to `region`, with no camera frame to cut to.
pub fn narrowed(frame: &RawFrame, region: Rect) -> RawFrame {
    let mut out = frame.clone();
    out.crop = Some(region);
    out.shot.camera_frame = None;
    out
}

/// The middle of a developed region's picture, its margin cut off:
/// `rgb` is `width` by `height`, three bytes a pixel.
pub fn cut(rgb: &[u8], width: u32, height: u32) -> (u32, u32, Vec<u8>) {
    let m = |len: u32| (len.saturating_sub(SIDE as u32) / 2, len.min(SIDE as u32));
    let ((x0, w), (y0, h)) = (m(width), m(height));
    let mut out = Vec::with_capacity((w * h * 3) as usize);
    for y in y0..y0 + h {
        let row = ((y * width + x0) * 3) as usize;
        out.extend_from_slice(&rgb[row..row + (w * 3) as usize]);
    }
    (w, h, out)
}
