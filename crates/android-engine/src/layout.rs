//! The editor's tabs (§5038), by how a picture is worked on rather than
//! by the engine's stage: the frame, the light, the curve, the detail,
//! the masks, the repairs, the finish, and the rest. Each control is the
//! develop's own (`panels`, `expand`, `frame`), set by its id as before;
//! a tab only places it and may name it so it reads on its own. Moving a
//! control changes neither what it does nor what an edit means.
//!
//! Copyright (C) 2026 rollk2. GPL-3.0-or-later.

use std::collections::HashMap;

use greycard_edit::Edit;

use crate::panels::{self, PanelInfo, RowInfo};

/// What a tab holds, in order.
pub enum Item {
    /// A control by id, with a name of the tab's own or its own.
    Row(&'static str, Option<&'static str>),
    /// A section shut until opened, everything after it to the next
    /// section in it.
    Fold(&'static str, &'static str),
    /// A section always open.
    Heading(&'static str, &'static str),
}

use Item::{Fold, Heading, Row};

/// The tabs the app draws from rows; `local` and `heal` are drawn by the
/// app alone.
pub const FRAME: &str = "frame";
pub const LOCAL: &str = "local";
pub const HEAL: &str = "heal";

pub const TABS: [(&str, &str, &[Item]); 8] = [
    (
        FRAME,
        "FRAME",
        &[Row("frame.aspect", None), Row("frame.angle", None)],
    ),
    (
        "light",
        "LIGHT",
        &[
            Row("basic.exposure", None),
            Row("basic.contrast", None),
            Row("basic.whites", None),
            Row("basic.midtones", None),
            Row("basic.blacks", None),
            Fold("fold.zones", "Zones"),
            Row("zone.8", None),
            Row("zone.7", None),
            Row("zone.6", None),
            Row("zone.5", None),
            Row("zone.4", None),
            Row("zone.3", None),
            Row("zone.2", None),
            Row("zone.1", None),
            Row("zone.0", None),
            Fold("fold.zone-mask", "Zone mask"),
            Row("guide.smoothing", None),
            Row("guide.edges", None),
            Row("guide.contrast", None),
            Row("guide.exposure", None),
        ],
    ),
    (
        "curve",
        "CURVE",
        &[
            Row("curve.preset", None),
            Row("curve", None),
            Fold("fold.levels", "Levels"),
            Row("curve.in-black", None),
            Row("curve.in-white", None),
            Row("curve.out-black", None),
            Row("curve.out-white", None),
        ],
    ),
    (
        "detail",
        "DETAIL",
        &[
            Row("diffuse.preset", None),
            Row("diffuse.strength", Some("Sharpen strength")),
            Heading("heading.local", "Local contrast"),
            Row("local.amount", None),
            Row("local.detail", Some("Local detail")),
            Row("local.highlights", Some("Local highlights")),
            Row("local.shadows", Some("Local shadows")),
            Heading("heading.denoise", "Denoise"),
            Row("denoise.mode", None),
            Row("denoise.strength", Some("Denoise strength")),
            Row("denoise.detail", Some("Denoise detail")),
            Row("denoise.shadows", Some("Denoise shadows")),
            Row("denoise.grain", None),
            Fold("fold.equalizer", "Contrast equalizer"),
            Row("eq.fine", None),
            Row("eq.medium", None),
            Row("eq.coarse", None),
            Row("eq.structure", None),
            Row("eq.scales", None),
        ],
    ),
    (LOCAL, "LOCAL", &[]),
    (HEAL, "HEAL", &[]),
    (
        "finish",
        "FINISH",
        &[
            Heading("heading.vignette", "Vignette"),
            Row("vignette.amount", None),
            Row("vignette.midpoint", None),
            Row("vignette.feather", None),
            Row("vignette.roundness", None),
            Heading("heading.solarize", "Solarize"),
            Row("solarize.kind", None),
            Row("solarize.strength", Some("Solarize strength")),
            Heading("heading.borders", "Borders"),
            Row("expand.ratio", None),
            Row("expand.all", None),
            Row("expand.top", None),
            Row("expand.bottom", None),
            Row("expand.left", None),
            Row("expand.right", None),
            Row("expand.level", None),
        ],
    ),
    (
        "advanced",
        "ADVANCED",
        &[
            Fold("fold.display", "Display transform"),
            Row("display.transform", Some("Transform")),
            Row("display.contrast", Some("Transform contrast")),
            Row("display.shoulder", None),
            Row("display.toe", None),
            Row("display.white", None),
            Row("display.black", None),
            Fold("fold.highlights", "Highlights"),
            Row("highlights.inpaint", None),
            Row("highlights.radius", None),
            Fold("fold.raw", "Raw"),
            Row("denoise.raw-auto", None),
            Row("denoise.raw", None),
        ],
    ),
];

pub fn tabs() -> Vec<PanelInfo> {
    TABS.iter()
        .map(|(name, title, _)| PanelInfo {
            name: (*name).into(),
            title: (*title).into(),
        })
        .collect()
}

/// Every control of the develop over `edit`, by id: the panels', the
/// expand's, the frame's.
fn controls(edit: &Edit) -> HashMap<String, RowInfo> {
    let mono = edit.mono.as_deref().cloned().unwrap_or_default();
    panels::DEVELOP
        .iter()
        .flat_map(|p| panels::rows(p, &mono))
        .chain(crate::expand::rows(&mono))
        .chain(crate::frame::rows(&edit.geometry))
        .filter(|r| r.kind != "fold" && r.kind != "heading")
        .map(|r| (r.id.clone(), r))
        .collect()
}

fn title(kind: &str, id: &str, label: &str) -> RowInfo {
    RowInfo {
        id: id.into(),
        kind: kind.into(),
        label: label.into(),
        min: 0.0,
        max: 0.0,
        default: 0.0,
        step: 0.0,
        scale: 1.0,
        places: 0,
        unit: String::new(),
        value: 0.0,
        on: false,
        current: String::new(),
        options: Vec::new(),
        enabled: true,
        points: Vec::new(),
        values: Vec::new(),
    }
}

/// Tab `name`'s rows over `edit`: its controls the develop has, named as
/// the tab names them, and its sections, one with nothing under it left
/// out. None for a tab of the app's own or not known.
pub fn rows(name: &str, edit: &Edit) -> Vec<RowInfo> {
    let Some((_, _, items)) = TABS.iter().find(|(n, _, _)| *n == name) else {
        return Vec::new();
    };
    let all = controls(edit);
    let placed: Vec<RowInfo> = items
        .iter()
        .filter_map(|item| match item {
            Row(id, label) => all.get(*id).map(|r| RowInfo {
                label: label.map_or_else(|| r.label.clone(), String::from),
                ..r.clone()
            }),
            Fold(id, label) => Some(title("fold", id, label)),
            Heading(id, label) => Some(title("heading", id, label)),
        })
        .collect();
    let is_title = |r: &RowInfo| r.kind == "fold" || r.kind == "heading";
    placed
        .iter()
        .enumerate()
        .filter(|(i, r)| !is_title(r) || placed.get(i + 1).is_some_and(|n| !is_title(n)))
        .map(|(_, r)| r.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every control the develop's panels, the expand and the frame have
    /// is in one tab, once; and every control a tab names is one of them.
    #[test]
    fn every_control_is_placed_once() {
        let edit = Edit::default();
        let all = controls(&edit);
        let mut seen: HashMap<&str, usize> = HashMap::new();
        for (_, _, items) in &TABS {
            for item in *items {
                if let Row(id, _) = item {
                    assert!(all.contains_key(*id), "{id} is no control");
                    *seen.entry(id).or_default() += 1;
                }
            }
        }
        for id in all.keys() {
            assert_eq!(
                seen.get(id.as_str()),
                Some(&1),
                "{id} placed {:?} times",
                seen.get(id.as_str())
            );
        }
    }

    #[test]
    fn a_tab_names_its_controls_and_keeps_their_values() {
        let edit = Edit::default();
        let detail = rows("detail", &edit);
        let strength: Vec<&str> = detail
            .iter()
            .filter(|r| r.id.ends_with(".strength"))
            .map(|r| r.label.as_str())
            .collect();
        assert_eq!(strength, ["Sharpen strength", "Denoise strength"]);
        // No two controls of a tab read alike.
        for (name, _, _) in &TABS {
            let rows = rows(name, &edit);
            let mut labels: Vec<&str> = rows
                .iter()
                .filter(|r| r.kind != "fold" && r.kind != "heading")
                .map(|r| r.label.as_str())
                .collect();
            labels.sort();
            let n = labels.len();
            labels.dedup();
            assert_eq!(labels.len(), n, "{name} has two controls named alike");
        }
        // The light's exposure is BASIC's, value and range.
        let mono = mono_core::MonoEdit::default();
        let basic = panels::rows("mono-basic", &mono);
        let a = basic.iter().find(|r| r.id == "basic.exposure").unwrap();
        let b = rows("light", &edit)
            .into_iter()
            .find(|r| r.id == "basic.exposure")
            .unwrap();
        assert_eq!(*a, b);
        assert!(rows(LOCAL, &edit).is_empty() && rows("nothing", &edit).is_empty());
        assert_eq!(
            tabs().iter().map(|t| t.title.as_str()).collect::<Vec<_>>(),
            [
                "FRAME", "LIGHT", "CURVE", "DETAIL", "LOCAL", "HEAL", "FINISH", "ADVANCED"
            ]
        );
    }
}
