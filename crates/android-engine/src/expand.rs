//! Expand, as Snapseed has it (§5035): canvas added round the finished
//! picture, by side or to a ratio, in a grey from black to white. It
//! goes on last, after the finish, so the develop and the look never see
//! it; the export and the app's picture take it alike. Its controls are
//! a panel of the app's own, beside the develop's.
//!
//! Copyright (C) 2026 rollk2. GPL-3.0-or-later.

use greycard_render::export::{Pixels, Rendered, Space};
use mono_core::MonoEdit;
use mono_core::edit::Expand;

use crate::panels::{PanelInfo, RowInfo, Value};

/// The panel's name, as the app asks for its rows.
pub const PANEL: &str = "expand";
/// The ratios offered, by name, width over height; "None" for the sides.
pub const RATIOS: [(&str, f32); 8] = [
    ("None", 0.0),
    ("1:1", 1.0),
    ("4:5", 0.8),
    ("5:4", 1.25),
    ("3:2", 1.5),
    ("2:3", 2.0 / 3.0),
    ("16:9", 16.0 / 9.0),
    ("9:16", 9.0 / 16.0),
];
const RATIO: &str = "expand.ratio";
const ALL: &str = "expand.all";
const SIDES: [(&str, &str); 4] = [
    ("expand.top", "Top"),
    ("expand.bottom", "Bottom"),
    ("expand.left", "Left"),
    ("expand.right", "Right"),
];
const LEVEL: &str = "expand.level";

pub fn panel() -> PanelInfo {
    PanelInfo {
        name: PANEL.into(),
        title: "EXPAND".into(),
    }
}

/// `pixels`, `width` by `height` with `channels` samples a pixel, with
/// `sides` (top, bottom, left, right) of `fill` round it, and its new
/// size. The CPU reference every picture's expand goes through.
pub fn pad<T: Copy>(
    pixels: &[T],
    width: u32,
    height: u32,
    channels: usize,
    sides: [u32; 4],
    fill: &[T],
) -> (Vec<T>, u32, u32) {
    let [t, b, l, r] = sides;
    let (ow, oh) = (width + l + r, height + t + b);
    debug_assert_eq!(fill.len(), channels);
    debug_assert_eq!(pixels.len(), width as usize * height as usize * channels);
    let mut out = Vec::with_capacity(ow as usize * oh as usize * channels);
    let fill_n = |out: &mut Vec<T>, n: u32| {
        for _ in 0..n {
            out.extend_from_slice(fill);
        }
    };
    fill_n(&mut out, ow * t);
    for row in pixels
        .chunks_exact((width as usize * channels).max(1))
        .take(height as usize)
    {
        fill_n(&mut out, l);
        out.extend_from_slice(row);
        fill_n(&mut out, r);
    }
    fill_n(&mut out, ow * b);
    (out, ow, oh)
}

/// A value encoded with the sRGB curve, in linear light.
fn srgb_decode(v: f32) -> f32 {
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

/// The canvas's grey as a sample of a picture in `space`, 0 to 1: a
/// grey file in its own curve, a color one by the space's recode of the
/// sRGB value the screen shows.
pub fn sample(level: f32, space: Space, grey: bool) -> f32 {
    let level = level.clamp(0.0, 1.0);
    if grey {
        space.for_grey().grey_encode(srgb_decode(level))
    } else {
        space.recode(level)
    }
}

/// `expand` on a finished picture about to be written in `space`; its
/// HDR gain, if any, grown alike with no gain on the canvas.
pub fn rendered(r: &mut Rendered, expand: &Expand, space: Space) {
    let sides = expand.pixels(r.width, r.height);
    if sides == [0; 4] {
        return;
    }
    let grey = r.is_grey();
    let channels = if grey { 1 } else { 3 };
    let v = sample(expand.held().level, space, grey);
    let (w, h) = (r.width, r.height);
    let (width, height) = match &mut r.pixels {
        Pixels::Eight(p) => {
            let fill = vec![(v * 255.0).round() as u8; channels];
            let (out, ow, oh) = pad(p, w, h, channels, sides, &fill);
            *p = out;
            (ow, oh)
        }
        Pixels::Sixteen(p) => {
            let fill = vec![(v * 65535.0).round() as u16; channels];
            let (out, ow, oh) = pad(p, w, h, channels, sides, &fill);
            *p = out;
            (ow, oh)
        }
    };
    if let Some(g) = &mut r.gain
        && g.len() == w as usize * h as usize
    {
        *g = pad(g, w, h, 1, sides, &[0.0]).0;
    }
    r.width = width;
    r.height = height;
}

/// `expand` on the app's picture, four bytes a pixel as the screen shows
/// it: its size and bytes.
pub fn rgba(width: u32, height: u32, rgba: Vec<u8>, expand: &Expand) -> (u32, u32, Vec<u8>) {
    let sides = expand.pixels(width, height);
    if sides == [0; 4] {
        return (width, height, rgba);
    }
    let v = (expand.held().level * 255.0).round() as u8;
    let (out, w, h) = pad(&rgba, width, height, 4, sides, &[v, v, v, 255]);
    (w, h, out)
}

/// The ratio's name for `ratio`, "None" for none and for one not offered.
fn ratio_name(ratio: f32) -> &'static str {
    RATIOS
        .iter()
        .find(|(_, r)| (r - ratio).abs() < 1e-4)
        .map_or("None", |(n, _)| n)
}

fn slider(id: &str, label: &str, value: f32, max: f32, default: f32, enabled: bool) -> RowInfo {
    RowInfo {
        id: id.into(),
        kind: "slider".into(),
        label: label.into(),
        min: 0.0,
        max,
        default,
        step: 0.005,
        scale: 100.0,
        places: 1,
        unit: " %".into(),
        value,
        on: false,
        current: String::new(),
        options: Vec::new(),
        enabled,
        points: Vec::new(),
        values: Vec::new(),
    }
}

/// The panel's controls over `edit`: the ratio, the sides when there is
/// none (all four at once, or each), and the canvas's grey.
pub fn rows(edit: &MonoEdit) -> Vec<RowInfo> {
    let e = edit.expand.held();
    let free = e.ratio == 0.0;
    let sides = [e.top, e.bottom, e.left, e.right];
    let even = sides.iter().all(|s| *s == sides[0]);
    let mut rows = vec![RowInfo {
        kind: "choice".into(),
        current: ratio_name(e.ratio).into(),
        options: RATIOS.iter().map(|(n, _)| n.to_string()).collect(),
        ..slider(RATIO, "Ratio", 0.0, 0.0, 0.0, true)
    }];
    rows.push(slider(
        ALL,
        "All sides",
        if even { sides[0] } else { 0.0 },
        Expand::MAX,
        0.0,
        free,
    ));
    for ((id, label), v) in SIDES.iter().zip(sides) {
        rows.push(slider(id, label, v, Expand::MAX, 0.0, free));
    }
    rows.push(RowInfo {
        unit: String::new(),
        places: 0,
        step: 0.01,
        ..slider(
            LEVEL,
            "Canvas (black 0, white 100)",
            e.level,
            1.0,
            1.0,
            true,
        )
    });
    rows
}

/// Whether `id` is one of the panel's controls.
pub fn owns(id: &str) -> bool {
    id == RATIO || id == ALL || id == LEVEL || SIDES.iter().any(|(s, _)| *s == id)
}

/// `edit` with control `id` of the panel at `value`; none for a value
/// the control does not take.
pub fn applied(edit: &MonoEdit, id: &str, value: &Value) -> Option<MonoEdit> {
    let mut out = edit.clone();
    let e = &mut out.expand;
    match (id, value) {
        (RATIO, Value::Choice { name }) => {
            e.ratio = RATIOS.iter().find(|(n, _)| n == name)?.1;
        }
        (LEVEL, Value::Number { value }) if value.is_finite() => e.level = value.clamp(0.0, 1.0),
        (ALL, Value::Number { value }) if value.is_finite() => {
            let v = value.clamp(0.0, Expand::MAX);
            (e.top, e.bottom, e.left, e.right) = (v, v, v, v);
        }
        (id, Value::Number { value }) if value.is_finite() => {
            let at = SIDES.iter().position(|(s, _)| *s == id)?;
            let v = value.clamp(0.0, Expand::MAX);
            match at {
                0 => e.top = v,
                1 => e.bottom = v,
                2 => e.left = v,
                _ => e.right = v,
            }
        }
        _ => return None,
    }
    Some(out)
}

/// The words for a change of the panel, for the step's label; none
/// where it did not change.
pub fn describe(before: &MonoEdit, after: &MonoEdit) -> Option<String> {
    let (b, a) = (before.expand, after.expand);
    if a == b {
        None
    } else if a.ratio != b.ratio {
        Some(format!("Expand: {}", ratio_name(a.ratio)))
    } else if a.level != b.level {
        Some("Expand: canvas".into())
    } else {
        Some("Expand: sides".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pad_puts_the_picture_inside_its_sides() {
        // 2 by 2, one sample a pixel: 1 2 / 3 4, a side each way.
        let (out, w, h) = pad(&[1u8, 2, 3, 4], 2, 2, 1, [1, 0, 2, 1], &[9]);
        assert_eq!((w, h), (5, 3));
        #[rustfmt::skip]
        assert_eq!(out, vec![
            9, 9, 9, 9, 9,
            9, 9, 1, 2, 9,
            9, 9, 3, 4, 9,
        ]);
        // Nothing added: the picture as it was.
        let (same, w, h) = pad(&[1u16, 2, 3, 4, 5, 6], 1, 2, 3, [0; 4], &[0, 0, 0]);
        assert_eq!((same, w, h), (vec![1, 2, 3, 4, 5, 6], 1, 2));
    }

    #[test]
    fn a_rendered_picture_grows_with_its_canvas_in_its_space() {
        let square = Expand {
            ratio: 1.0,
            level: 1.0,
            ..Default::default()
        };
        // A grey picture 4 by 2 to a square, white, an HDR gain with it.
        let mut r = Rendered {
            width: 4,
            height: 2,
            pixels: Pixels::Sixteen(vec![100; 8]),
            gain: Some(vec![1.0; 8]),
        };
        rendered(&mut r, &square, Space::Srgb);
        assert_eq!((r.width, r.height), (4, 4));
        let Pixels::Sixteen(p) = &r.pixels else {
            panic!()
        };
        assert_eq!(&p[..4], &[65535; 4]);
        assert_eq!(&p[4..12], &[100; 8]);
        let g = r.gain.as_ref().unwrap();
        assert_eq!((g[0], g[4], g.len()), (0.0, 1.0, 16));
        // A color picture, black on the left only.
        let left = Expand {
            left: 0.5,
            level: 0.0,
            ..Default::default()
        };
        let mut c = Rendered {
            width: 2,
            height: 1,
            pixels: Pixels::Eight(vec![50; 6]),
            gain: None,
        };
        rendered(&mut c, &left, Space::Srgb);
        assert_eq!((c.width, c.height), (3, 1));
        let Pixels::Eight(p) = &c.pixels else {
            panic!()
        };
        assert_eq!(p, &vec![0, 0, 0, 50, 50, 50, 50, 50, 50]);
    }

    #[test]
    fn a_mid_grey_reads_as_the_screen_shows_it() {
        // sRGB as it is; a grey file's gamma 2.2 from the same light.
        assert!((sample(0.5, Space::Srgb, false) - 0.5).abs() < 1e-6);
        let grey = sample(0.5, Space::Srgb, true);
        assert!(
            (grey - srgb_decode(0.5).powf(1.0 / 2.2)).abs() < 1e-6,
            "{grey}"
        );
        assert_eq!(sample(1.0, Space::Srgb, true), 1.0);
        assert_eq!(sample(0.0, Space::Srgb, true), 0.0);
    }

    #[test]
    fn the_panel_sets_what_it_shows() {
        let edit = MonoEdit::default();
        let shown = rows(&edit);
        assert_eq!(shown[0].current, "None");
        assert!(shown.iter().all(|r| owns(&r.id)));
        let all = applied(&edit, ALL, &Value::Number { value: 0.1 }).unwrap();
        assert_eq!((all.expand.top, all.expand.right), (0.1, 0.1));
        assert_eq!(rows_value(&all, ALL), 0.1);
        let one = applied(&all, "expand.left", &Value::Number { value: 0.3 }).unwrap();
        assert_eq!(rows_value(&one, ALL), 0.0);
        assert_eq!(rows_value(&one, "expand.left"), 0.3);
        let square = applied(&one, RATIO, &Value::Choice { name: "1:1".into() }).unwrap();
        assert_eq!(square.expand.ratio, 1.0);
        assert!(!rows(&square)[1].enabled);
        assert_eq!(describe(&one, &square).as_deref(), Some("Expand: 1:1"));
        assert!(applied(&edit, RATIO, &Value::Choice { name: "7:3".into() }).is_none());
        assert!(applied(&edit, LEVEL, &Value::Switch { on: true }).is_none());
        assert!(applied(&edit, "expand.top", &Value::Number { value: f32::NAN }).is_none());
        // The app's picture alike: grey 128 round a 1 by 1.
        let half = Expand {
            top: 1.0,
            level: 0.5,
            ..Default::default()
        };
        let (w, h, px) = super::rgba(1, 1, vec![1, 2, 3, 255], &half);
        assert_eq!((w, h), (1, 2));
        assert_eq!(px, vec![128, 128, 128, 255, 1, 2, 3, 255]);
    }

    fn rows_value(edit: &MonoEdit, id: &str) -> f32 {
        rows(edit).into_iter().find(|r| r.id == id).unwrap().value
    }
}
