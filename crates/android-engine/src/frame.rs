//! FRAME (§5038): the crop and the straighten of the edit's geometry
//! (`greycard_edit::geometry`), set on the GPU view by a frame with
//! handles, an aspect, and an angle. While the tab is up the view shows
//! the whole picture, straightened, and the app draws the crop over it;
//! elsewhere the view shows the crop, as the export does. The develop
//! never sees either: both are drawn from the kept develop.
//!
//! Copyright (C) 2026 rollk2. GPL-3.0-or-later.

use greycard_edit::Edit;
use greycard_edit::geometry::{Aspect, Crop, Geometry, Handle, MAX_ANGLE};

use crate::panels::{RowInfo, Value};

pub const ASPECT: &str = "frame.aspect";
pub const ANGLE: &str = "frame.angle";

/// The aspects offered, by name. A ratio is stored as landscape and
/// `portrait` stands it up (`Aspect::ratio`), so 4:5 is 5:4 stood up.
pub const ASPECTS: [(&str, Aspect, Option<bool>); 6] = [
    ("Free", Aspect::Free, None),
    ("Original", Aspect::Original, None),
    ("1:1", Aspect::Ratio { w: 1.0, h: 1.0 }, None),
    ("4:5", Aspect::Ratio { w: 5.0, h: 4.0 }, Some(true)),
    ("3:2", Aspect::Ratio { w: 3.0, h: 2.0 }, None),
    ("16:9", Aspect::Ratio { w: 16.0, h: 9.0 }, None),
];

/// Whether control `id` is the frame's.
pub fn owns(id: &str) -> bool {
    id == ASPECT || id == ANGLE
}

/// The aspect's name: one offered, or what the desktop calls another.
pub fn aspect_name(aspect: Aspect) -> String {
    ASPECTS
        .iter()
        .find(|(_, a, _)| same(*a, aspect))
        .map_or_else(
            || {
                let (name, custom) = aspect.name();
                custom.unwrap_or_else(|| name.to_string())
            },
            |(n, _, _)| n.to_string(),
        )
}

fn same(a: Aspect, b: Aspect) -> bool {
    match (a, b) {
        (Aspect::Ratio { w: aw, h: ah }, Aspect::Ratio { w: bw, h: bh }) => {
            let (ra, rb) = (aw / ah, bw / bh);
            let up = |r: f32| if r >= 1.0 { r } else { 1.0 / r };
            (up(ra) - up(rb)).abs() < 1e-4
        }
        _ => a == b,
    }
}

/// The tab's controls: the aspect and the angle.
pub fn rows(geometry: &Geometry) -> Vec<RowInfo> {
    vec![
        RowInfo {
            id: ASPECT.into(),
            kind: "choice".into(),
            label: "Aspect".into(),
            min: 0.0,
            max: 0.0,
            default: 0.0,
            step: 0.0,
            scale: 1.0,
            places: 0,
            unit: String::new(),
            value: 0.0,
            on: geometry.portrait,
            current: aspect_name(geometry.aspect),
            options: ASPECTS.iter().map(|(n, _, _)| n.to_string()).collect(),
            enabled: true,
            points: Vec::new(),
            values: Vec::new(),
        },
        RowInfo {
            id: ANGLE.into(),
            kind: "slider".into(),
            label: "Straighten".into(),
            min: -MAX_ANGLE,
            max: MAX_ANGLE,
            default: 0.0,
            step: 0.1,
            scale: 1.0,
            places: 1,
            unit: "°".into(),
            value: geometry.angle,
            on: false,
            current: String::new(),
            options: Vec::new(),
            enabled: true,
            points: Vec::new(),
            values: Vec::new(),
        },
    ]
}

/// What a source `size` (pixels) shows under `geometry` while framed:
/// the whole of the straightened picture, the largest of the plane's
/// own shape that lies on it, whatever the crop and the camera's frame.
pub fn whole(geometry: &Geometry, (w, h): (f32, f32)) -> Geometry {
    let (pw, ph) = geometry.plane_size(w, h);
    let mut g = Geometry {
        crop: None,
        aspect: Aspect::Free,
        portrait: false,
        ..geometry.clone()
    };
    g.crop = Some(g.largest_fit((0.5, 0.5), pw / ph.max(1.0), w, h));
    g
}

/// The crop in force's width over height, in pixels.
fn shape(g: &Geometry, (w, h): (f32, f32), camera: Option<Crop>) -> f32 {
    let (pw, ph) = g.plane_size(w, h);
    let c = g.effective_crop(w, h, camera);
    (c.w * pw) / (c.h * ph).max(1e-6)
}

/// `geometry` with the aspect named `name`: the largest crop of it about
/// the crop's centre; Free keeps the crop as it is. None for a name not
/// offered.
pub fn with_aspect(
    geometry: &Geometry,
    name: &str,
    size: (f32, f32),
    camera: Option<Crop>,
) -> Option<Geometry> {
    let &(_, aspect, portrait) = ASPECTS.iter().find(|(n, _, _)| *n == name)?;
    let (w, h) = size;
    let now = geometry.effective_crop(w, h, camera);
    let mut g = geometry.with_aspect(aspect, w, h, camera);
    if let Some(p) = portrait {
        g.portrait = p;
    }
    g.crop = Some(now);
    if let Some(ratio) = g.ratio(w, h, camera) {
        g.crop = Some(g.largest_fit(now.center(), ratio, w, h));
    }
    Some(g)
}

/// `geometry` with its crop turned on end, about its centre: the
/// largest of the other way up that lies on the picture.
pub fn swapped(geometry: &Geometry, size: (f32, f32), camera: Option<Crop>) -> Geometry {
    let (w, h) = size;
    let now = geometry.effective_crop(w, h, camera);
    let ratio = shape(geometry, size, camera);
    let mut g = geometry.clone();
    if matches!(g.aspect, Aspect::Original | Aspect::Ratio { .. }) {
        g.portrait = !g.portrait;
    }
    g.crop = Some(g.largest_fit(now.center(), 1.0 / ratio.max(1e-6), w, h));
    g
}

/// `geometry` turned to `degrees`, held to ±[`MAX_ANGLE`]: a crop that
/// no longer lies on the picture shrinks about its centre to the
/// largest of its shape that does.
pub fn angled(
    geometry: &Geometry,
    degrees: f32,
    size: (f32, f32),
    camera: Option<Crop>,
) -> Geometry {
    let (w, h) = size;
    let ratio = shape(geometry, size, camera);
    let mut g = geometry.clone();
    g.angle = if degrees.is_finite() {
        degrees.clamp(-MAX_ANGLE, MAX_ANGLE)
    } else {
        0.0
    };
    if let Some(c) = g.crop
        && !g.fits(&c, w, h)
    {
        g.crop = Some(g.largest_fit(c.center(), ratio, w, h));
    }
    g
}

/// `geometry` with the crop `start` dragged by handle `handle` (clockwise
/// from the top left, 8 the whole) by `delta`, fractions of the plane,
/// kept on the picture and to the aspect.
pub fn dragged(
    geometry: &Geometry,
    start: &Crop,
    handle: i32,
    delta: (f32, f32),
    size: (f32, f32),
    camera: Option<Crop>,
) -> Option<Geometry> {
    let handle = Handle::from_index(handle)?;
    let (w, h) = size;
    let ratio = geometry.ratio(w, h, camera);
    let mut g = geometry.clone();
    g.crop = Some(geometry.drag_within(start, handle, delta.0, delta.1, ratio, size));
    Some(g)
}

/// `geometry` back to the whole picture: no crop, the aspect free; the
/// angle stays, which has its own reset.
pub fn reset(geometry: &Geometry) -> Geometry {
    Geometry {
        crop: None,
        aspect: Aspect::Free,
        portrait: false,
        ..geometry.clone()
    }
}

/// `edit` with control `id` at `value`; none for a value it does not take.
pub fn applied(
    edit: &Edit,
    id: &str,
    value: &Value,
    size: (f32, f32),
    camera: Option<Crop>,
) -> Option<Edit> {
    let geometry = match (id, value) {
        (ASPECT, Value::Choice { name }) => with_aspect(&edit.geometry, name, size, camera)?,
        (ANGLE, Value::Number { value }) => angled(&edit.geometry, *value, size, camera),
        _ => return None,
    };
    Some(Edit {
        geometry,
        ..edit.clone()
    })
}

/// The words for a change of the frame, for the step's label.
pub fn describe(before: &Edit, after: &Edit) -> Option<String> {
    let (a, b) = (&before.geometry, &after.geometry);
    if a == b {
        return None;
    }
    Some(if !same(a.aspect, b.aspect) {
        format!("Aspect {}", aspect_name(b.aspect))
    } else if a.angle != b.angle {
        format!("Straighten {:.1}°", b.angle)
    } else if a.portrait != b.portrait {
        "Aspect turned".into()
    } else {
        "Crop".into()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: (f32, f32) = (6000.0, 4000.0);

    fn pixels(g: &Geometry) -> (f32, f32) {
        let c = g.effective_crop(SIZE.0, SIZE.1, None);
        let (pw, ph) = g.plane_size(SIZE.0, SIZE.1);
        (c.w * pw, c.h * ph)
    }

    #[test]
    fn each_aspect_frames_its_shape_on_the_picture() {
        let g = Geometry::default();
        for (name, want) in [
            ("1:1", 1.0),
            ("4:5", 0.8),
            ("3:2", 1.5),
            ("16:9", 16.0 / 9.0),
        ] {
            let a = with_aspect(&g, name, SIZE, None).unwrap();
            let (w, h) = pixels(&a);
            assert!((w / h - want).abs() < 1e-2, "{name}: {w}x{h}");
            assert!(
                a.fits(&a.crop.unwrap(), SIZE.0, SIZE.1),
                "{name} off the picture"
            );
            assert_eq!(aspect_name(a.aspect), name);
        }
        // Original is the picture's own; Free keeps the crop.
        let o = with_aspect(&g, "Original", SIZE, None).unwrap();
        assert!((pixels(&o).0 / pixels(&o).1 - 1.5).abs() < 1e-3);
        let square = with_aspect(&g, "1:1", SIZE, None).unwrap();
        let free = with_aspect(&square, "Free", SIZE, None).unwrap();
        assert_eq!(free.crop, square.crop);
        assert!(with_aspect(&g, "35 mm", SIZE, None).is_none());
        // A row reads the aspect back.
        assert_eq!(rows(&square.clone())[0].current, "1:1");
        assert_eq!(rows(&square)[1].value, 0.0);
    }

    #[test]
    fn a_swap_stands_the_crop_on_end_and_back() {
        let g = with_aspect(&Geometry::default(), "3:2", SIZE, None).unwrap();
        let up = swapped(&g, SIZE, None);
        let (w, h) = pixels(&up);
        assert!((h / w - 1.5).abs() < 1e-2, "{w}x{h}");
        assert!(up.portrait);
        let back = swapped(&up, SIZE, None);
        assert!((pixels(&back).0 / pixels(&back).1 - 1.5).abs() < 1e-2);
        // Free turns its own shape.
        let free = Geometry {
            crop: Some(Crop {
                x: 0.1,
                y: 0.1,
                w: 0.5,
                h: 0.3,
            }),
            ..Geometry::default()
        };
        let (w0, h0) = pixels(&free);
        let (w1, h1) = pixels(&swapped(&free, SIZE, None));
        assert!((w0 / h0 - h1 / w1).abs() < 1e-2);
    }

    #[test]
    fn a_straightened_crop_stays_on_the_picture_and_keeps_its_shape() {
        let g = with_aspect(&Geometry::default(), "3:2", SIZE, None).unwrap();
        let turned = angled(&g, 5.0, SIZE, None);
        assert_eq!(turned.angle, 5.0);
        let c = turned.crop.unwrap();
        assert!(turned.fits(&c, SIZE.0, SIZE.1));
        let (w, h) = pixels(&turned);
        assert!((w / h - 1.5).abs() < 1e-2);
        assert!(w < 6000.0);
        assert_eq!(angled(&g, 90.0, SIZE, None).angle, MAX_ANGLE);
        assert_eq!(angled(&g, f32::NAN, SIZE, None).angle, 0.0);
        // The whole picture while framing lies on the picture too.
        let all = whole(&turned, SIZE);
        assert!(all.fits(&all.crop.unwrap(), SIZE.0, SIZE.1));
        assert_eq!(all.angle, 5.0);
    }

    #[test]
    fn a_drag_keeps_the_crop_on_the_picture_and_to_its_aspect() {
        let g = with_aspect(&Geometry::default(), "1:1", SIZE, None).unwrap();
        let start = g.crop.unwrap();
        // The bottom right corner pulled in: still square.
        let small = dragged(&g, &start, 4, (-0.2, -0.1), SIZE, None).unwrap();
        let (w, h) = pixels(&small);
        assert!((w / h - 1.0).abs() < 1e-2 && w < 4000.0, "{w}x{h}");
        // Moved far out: held on the picture.
        let moved = dragged(&small, &small.crop.unwrap(), 8, (5.0, 5.0), SIZE, None).unwrap();
        assert!(moved.fits(&moved.crop.unwrap(), SIZE.0, SIZE.1));
        assert!(dragged(&g, &start, 9, (0.0, 0.0), SIZE, None).is_none());
        // Free takes any shape; reset is the whole picture, the angle kept.
        let free = Geometry {
            angle: 2.0,
            ..Geometry::default()
        };
        let start = free.effective_crop(SIZE.0, SIZE.1, None);
        let wide = dragged(&free, &start, 5, (0.0, -0.3), SIZE, None).unwrap();
        assert!(pixels(&wide).0 / pixels(&wide).1 > 2.0);
        let back = reset(&wide);
        assert_eq!(
            (back.crop, back.aspect, back.angle),
            (None, Aspect::Free, 2.0)
        );
    }

    #[test]
    fn a_frame_change_is_described_and_set_by_id() {
        let e = Edit::default();
        let a = applied(
            &e,
            ASPECT,
            &Value::Choice { name: "3:2".into() },
            SIZE,
            None,
        )
        .unwrap();
        assert_eq!(describe(&e, &a).as_deref(), Some("Aspect 3:2"));
        let b = applied(&a, ANGLE, &Value::Number { value: 1.5 }, SIZE, None).unwrap();
        assert_eq!(describe(&a, &b).as_deref(), Some("Straighten 1.5°"));
        assert!(applied(&e, ANGLE, &Value::Switch { on: true }, SIZE, None).is_none());
        assert_eq!(describe(&b, &b), None);
        // The rest of the edit is untouched.
        assert_eq!(b.mono, e.mono);
    }
}
