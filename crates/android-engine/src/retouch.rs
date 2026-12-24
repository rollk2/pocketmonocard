//! Heal and Clone, as Snapseed's Healing (§5037): a spot tapped or a
//! stroke brushed on the GPU view becomes a repair patch of the edit
//! (`greycard_edit::retouch`), which the develop applies from a source
//! it chooses itself. Fill is left out: it needs a model the app does not
//! ship (§5001).
//!
//! Copyright (C) 2026 rollk2. GPL-3.0-or-later.

use greycard_edit::Edit;
use greycard_edit::mask::Pos;
use greycard_edit::retouch::{Method, Patch};

use crate::masks::ViewPoint;
use crate::view::Map;

/// The methods the app offers.
pub const METHODS: [&str; 2] = ["Heal", "Clone"];

/// The smallest and largest patch, in units of the picture's width.
pub const RADIUS: (f32, f32) = (0.002, 0.2);

/// One patch as the app draws it on the view: its line (one point for a
/// spot), its radius, and where its source is, the patch's line moved
/// by the source's offset, once the develop has chosen one.
#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct PatchInfo {
    pub index: u32,
    pub method: String,
    pub points: Vec<ViewPoint>,
    pub radius: f32,
    pub source: Vec<ViewPoint>,
}

/// A new patch of `method` along `points` (masks' units, one for a spot),
/// `radius` wide in units of the picture's width, numbered after the
/// edit's others; none for a method the app does not offer or no point.
pub fn patch(edit: &Edit, method: &str, points: Vec<Pos>, radius: f32) -> Option<Patch> {
    if !METHODS.contains(&method) || points.is_empty() || !radius.is_finite() {
        return None;
    }
    let points: Vec<Pos> = points
        .into_iter()
        .filter(|p| p[0].is_finite() && p[1].is_finite())
        .collect();
    if points.is_empty() {
        return None;
    }
    Some(Patch {
        id: edit.retouch.next_id(),
        method: Method::from_name(method)?,
        points,
        radius: radius.clamp(RADIUS.0, RADIUS.1),
        ..Patch::default()
    })
}

/// `edit` with `patch` added at the end, the retouch switched on.
pub fn added(edit: &Edit, patch: Patch) -> Edit {
    let mut out = edit.clone();
    out.retouch.enabled = true;
    out.retouch.patches.push(patch);
    out
}

/// `edit` without its patch `index`; none for no such patch.
pub fn removed(edit: &Edit, index: usize) -> Option<Edit> {
    let mut out = edit.clone();
    (index < out.retouch.patches.len()).then(|| {
        out.retouch.patches.remove(index);
        out
    })
}

/// The step's words for a patch added.
pub fn words(patch: &Patch, edit: &Edit) -> String {
    let n = edit
        .retouch
        .patches
        .iter()
        .filter(|p| p.method == patch.method)
        .count();
    format!("{} {n}", patch.method.name())
}

/// The edit's Heal and Clone patches on the view `map` shows.
pub fn infos(edit: &Edit, map: &Map) -> Vec<PatchInfo> {
    let on = |p: &Pos| {
        let (x, y) = map.to_view(p[0], p[1]);
        ViewPoint { x, y }
    };
    edit.retouch
        .patches
        .iter()
        .enumerate()
        .filter(|(_, p)| p.method.sourced())
        .map(|(i, p)| PatchInfo {
            index: i as u32,
            method: p.method.name().into(),
            points: p.points.iter().map(on).collect(),
            radius: map.length_to_view(p.radius),
            source: p.source.map_or(Vec::new(), |s| {
                p.points
                    .iter()
                    .map(|q| on(&[q[0] + s[0], q[1] + s[1]]))
                    .collect()
            }),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_patch_is_made_only_of_what_the_app_offers() {
        let edit = Edit::default();
        let spot = patch(&edit, "Heal", vec![[0.5, 0.4]], 0.03).unwrap();
        assert_eq!((spot.id, spot.method, spot.source), (1, Method::Heal, None));
        assert!(patch(&edit, "Fill", vec![[0.5, 0.4]], 0.03).is_none());
        assert!(patch(&edit, "Heal", vec![], 0.03).is_none());
        assert!(patch(&edit, "Heal", vec![[f32::NAN, 0.0]], 0.03).is_none());
        assert_eq!(
            patch(&edit, "Clone", vec![[0.1, 0.1]], 9.0).unwrap().radius,
            RADIUS.1
        );
        // Added, numbered after the others, and taken off by index.
        let one = added(&edit, spot.clone());
        let next = patch(&one, "Clone", vec![[0.2, 0.2], [0.3, 0.2]], 0.01).unwrap();
        assert_eq!(next.id, 2);
        let two = added(&one, next.clone());
        assert_eq!(words(&next, &two), "Clone 1");
        assert_eq!(words(&spot, &two), "Heal 1");
        assert_eq!(removed(&two, 0).unwrap().retouch.patches, vec![next]);
        assert!(removed(&two, 2).is_none());
    }

    #[test]
    fn a_patch_and_its_source_go_on_the_view() {
        let g = greycard_edit::geometry::Geometry::default();
        let (map, ..) = Map::of(
            (1000.0, 500.0),
            &g,
            None,
            (500.0, 250.0),
            1.0,
            None,
            &Default::default(),
        );
        let mut edit = added(
            &Edit::default(),
            patch(&Edit::default(), "Heal", vec![[0.5, 0.25]], 0.02).unwrap(),
        );
        // No source chosen yet: none drawn.
        let before = infos(&edit, &map);
        assert!(before[0].source.is_empty());
        // The centre of the picture is the centre of the view; a radius
        // of 0.02 of 1000 pixels is 20, half that on a view at half size.
        assert!((before[0].points[0].x - 250.0).abs() < 1e-3);
        assert!((before[0].points[0].y - 125.0).abs() < 1e-3);
        assert!((before[0].radius - 10.0).abs() < 1e-3);
        edit.retouch.patches[0].source = Some([0.1, 0.0]);
        let after = infos(&edit, &map);
        assert!((after[0].source[0].x - 300.0).abs() < 1e-3);
    }
}
