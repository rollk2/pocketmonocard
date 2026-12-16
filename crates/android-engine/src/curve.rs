//! The tone curve in the app's hand: Monocard's own rules for a press, a
//! drag, and a double tap on its points (`mono_ui::curve`), and its line
//! by mono-tone's curve, so the phone's curve is the desktop's (§5008).
//!
//! Copyright (C) 2026 rollk2. GPL-3.0-or-later.

use mono_tone::point::MonotoneCurve;
use mono_ui::curve;

/// A point of the curve: input and output, 0 to 1, y up.
#[derive(uniffi::Record, Debug, Clone, Copy, PartialEq)]
pub struct CurvePoint {
    pub x: f32,
    pub y: f32,
}

/// The points after a press, and the one it took; none on a full curve.
#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct CurvePress {
    pub points: Vec<CurvePoint>,
    pub index: Option<u32>,
}

pub fn to_pairs(points: &[CurvePoint]) -> Vec<[f32; 2]> {
    points.iter().map(|p| [p.x, p.y]).collect()
}

pub fn from_pairs(points: &[[f32; 2]]) -> Vec<CurvePoint> {
    points.iter().map(|&[x, y]| CurvePoint { x, y }).collect()
}

/// A press at `x`, `y`: the point near it, or a new one there.
#[uniffi::export]
pub fn curve_press(points: Vec<CurvePoint>, x: f32, y: f32) -> CurvePress {
    let mut p = to_pairs(&points);
    let index = curve::press(&mut p, x, y).map(|i| i as u32);
    CurvePress {
        points: from_pairs(&p),
        index,
    }
}

/// Point `index` dragged to `x`, `y`, held between its neighbours.
#[uniffi::export]
pub fn curve_move(points: Vec<CurvePoint>, index: u32, x: f32, y: f32) -> Vec<CurvePoint> {
    let mut p = to_pairs(&points);
    curve::moved(&mut p, index as usize, x, y);
    from_pairs(&p)
}

/// A double tap at `x`, `y`: the point there taken out, never an end;
/// none where nothing was.
#[uniffi::export]
pub fn curve_remove(points: Vec<CurvePoint>, x: f32, y: f32) -> Option<Vec<CurvePoint>> {
    let mut p = to_pairs(&points);
    curve::remove(&mut p, x, y).then(|| from_pairs(&p))
}

/// The curve's outputs at `samples` inputs evenly from 0 to 1, for the
/// line drawn through the points.
#[uniffi::export]
pub fn curve_line(points: Vec<CurvePoint>, samples: u32) -> Vec<f32> {
    let line = MonotoneCurve::new(&to_pairs(&points));
    let n = samples.max(2);
    (0..n)
        .map(|k| line.at(k as f32 / (n - 1) as f32).clamp(0.0, 1.0))
        .collect()
}
