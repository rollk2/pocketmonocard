//! The RAW develop's panels as Monocard's own (`mono_ui::panel`) has
//! them, for the app to draw: the same controls, ranges, and defaults as
//! the desktop's, set by id.
//!
//! Copyright (C) 2026 rollk2. GPL-3.0-or-later.

use std::collections::{BTreeSet, HashSet};
use std::sync::LazyLock;

use mono_core::MonoEdit;
use mono_ui::MonoUiState;
use mono_ui::panel::{self, Kind, PANELS, Row};

use crate::curve::{CurvePoint, from_pairs};

/// The panels of the develop, in pipeline order: not the look, the
/// film, or the print. Monocard 0.8 put its panels by darkroom stage;
/// the highlights went to ADVANCED, beside the display transform and the
/// raw denoise (§5028). FINISH, the vignette and the solarize, came
/// after DETAIL (§5036).
pub const DEVELOP: [&str; 5] = [
    "mono-basic",
    "mono-light",
    "mono-detail",
    "mono-finish",
    "mono-advanced",
];

/// The film's and the print's panels, for their grain and their toning
/// alone (§5044, §5045): the film's stock and development and the
/// paper are not offered.
pub const FINISH: [(&str, &str); 2] = [("mono-film", "grain."), ("mono-print", "toning.")];

/// The kinds of row the app draws.
const DRAWN: [&str; 7] = [
    "slider", "toggle", "choice", "curve", "scales", "fold", "heading",
];

/// The learned denoisers' modes, which need ONNX Runtime, which the
/// app does not ship (§5001).
const LEARNED: [&str; 2] = ["Fast", "Best"];
const DENOISE: &str = "denoise.mode";

#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct PanelInfo {
    pub name: String,
    pub title: String,
}

/// One control as the app draws it: `mono_ui::panel::RowView`'s fields.
/// `kind` is `slider`, `toggle`, `choice`, or a section's title
/// (`fold`, `heading`). A slider shows `value * scale` to `places`
/// places, followed by `unit`.
#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct RowInfo {
    pub id: String,
    pub kind: String,
    pub label: String,
    pub min: f32,
    pub max: f32,
    pub default: f32,
    pub step: f32,
    pub scale: f32,
    pub places: u8,
    pub unit: String,
    pub value: f32,
    pub on: bool,
    pub current: String,
    pub options: Vec<String>,
    pub enabled: bool,
    /// A curve's points (`kind` `curve`); empty for every other row.
    pub points: Vec<CurvePoint>,
    /// The contrast equalizer's curve by scale (`kind` `scales`), one
    /// value a scale from the finest, -100 to 100 (§5018); empty for
    /// every other row.
    pub values: Vec<f32>,
}

/// What a control is set to.
#[derive(uniffi::Enum, Debug, Clone, PartialEq)]
pub enum Value {
    Number { value: f32 },
    Switch { on: bool },
    Choice { name: String },
}

/// The ids of the controls that change the edit, not the view.
static EDIT_IDS: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    PANELS
        .iter()
        .flat_map(|p| &p.rows)
        .filter_map(|r| match r {
            Row::Edit(c) => Some(c.id),
            Row::View(_) => None,
        })
        .collect()
});

pub fn panels() -> Vec<PanelInfo> {
    PANELS
        .iter()
        .filter(|p| DEVELOP.contains(&p.name))
        .map(|p| PanelInfo {
            name: p.name.into(),
            title: p.title.into(),
        })
        .collect()
}

/// Every fold of panel `name`, so that its rows are all on show.
fn folds(name: &str) -> BTreeSet<String> {
    PANELS
        .iter()
        .filter(|p| p.name == name)
        .flat_map(|p| &p.rows)
        .filter_map(|r| match r {
            Row::Edit(c) if matches!(c.kind, Kind::Fold) => Some(c.id.to_string()),
            _ => None,
        })
        .collect()
}

/// Panel `name`'s controls over `edit`, those the app draws; a section
/// title with nothing under it left out.
pub fn rows(name: &str, edit: &MonoEdit) -> Vec<RowInfo> {
    let only = FINISH.iter().find(|(p, _)| *p == name).map(|(_, ids)| *ids);
    if !DEVELOP.contains(&name) && only.is_none() {
        return Vec::new();
    }
    let state = MonoUiState::default();
    let drawn: Vec<RowInfo> = panel::rows(name, edit, &state, &folds(name))
        .into_iter()
        .filter(|r| DRAWN.contains(&r.kind) && EDIT_IDS.contains(r.id))
        .filter(|r| only.is_none_or(|ids| r.id.starts_with(ids)))
        .map(|r| {
            let mut options: Vec<String> = r.options.iter().map(|o| o.to_string()).collect();
            if r.id == DENOISE {
                options.retain(|o| !LEARNED.contains(&o.as_str()));
            }
            RowInfo {
                id: r.id.into(),
                kind: r.kind.into(),
                label: r.label.into(),
                min: r.min,
                max: r.max,
                default: r.default,
                step: r.step,
                scale: r.scale,
                places: r.places,
                unit: r.unit.into(),
                value: r.value,
                on: r.on,
                current: r.current.into(),
                options,
                enabled: r.enabled,
                points: if r.kind == "curve" {
                    from_pairs(&edit.curve.points)
                } else {
                    Vec::new()
                },
                values: if r.kind == "scales" {
                    panel::scales(edit).to_vec()
                } else {
                    Vec::new()
                },
            }
        })
        .collect();
    let title = |r: &RowInfo| r.kind == "fold" || r.kind == "heading";
    drawn
        .iter()
        .enumerate()
        .filter(|(i, r)| !title(r) || drawn.get(i + 1).is_some_and(|n| !title(n)))
        .map(|(_, r)| r.clone())
        .collect()
}

/// `edit` with control `id` set to `value`; none for an id the develop's
/// panels do not have, a value it does not take, or a learned denoiser.
pub fn applied(edit: &MonoEdit, id: &str, value: &Value) -> Option<MonoEdit> {
    if !EDIT_IDS.contains(id) {
        return None;
    }
    if let Value::Choice { name } = value
        && id == DENOISE
        && LEARNED.contains(&name.as_str())
    {
        return None;
    }
    let mut out = edit.clone();
    let mut state = MonoUiState::default();
    let set = match value {
        Value::Number { value } => panel::Value::Number(*value),
        Value::Switch { on } => panel::Value::Switch(*on),
        Value::Choice { name } => panel::Value::Choice(name),
    };
    panel::set(id, &mut out, &mut state, set).then_some(out)
}

/// `edit` with its tone curve through `points`, tidied as a curve must
/// be: inside the unit square, its inputs rising. A press at an edge
/// can put a second point on an end's input (`mono_ui::curve::press`
/// holds a new point between its neighbours, and before the first there
/// is no room); of points on one input the first in order is kept, which
/// at the left edge is the point the press put there and the finger
/// holds. None for fewer than two inputs, or more points than the editor
/// takes.
/// `edit` with the contrast equalizer's curve by scale at `values`, one
/// a scale from the finest, each held to -100 to 100, as the desktop's
/// editor sets it (`panel::set_scale`); none unless there is a value
/// for every scale, each a number.
pub fn with_scales(edit: &MonoEdit, values: &[f32]) -> Option<MonoEdit> {
    if values.len() != panel::SCALES || values.iter().any(|v| !v.is_finite()) {
        return None;
    }
    let mut out = edit.clone();
    for (i, v) in values.iter().enumerate() {
        panel::set_scale(&mut out, i, *v);
    }
    Some(out)
}

pub fn with_curve(edit: &MonoEdit, points: &[CurvePoint]) -> Option<MonoEdit> {
    let mut pairs: Vec<[f32; 2]> = crate::curve::to_pairs(points)
        .into_iter()
        .filter(|p| p.iter().all(|v| v.is_finite()))
        .map(|[x, y]| [x.clamp(0.0, 1.0), y.clamp(0.0, 1.0)])
        .collect();
    pairs.sort_by(|a, b| a[0].total_cmp(&b[0]));
    pairs.dedup_by(|later, first| later[0] == first[0]);
    if pairs.len() < 2 || pairs.len() > mono_ui::curve::MAX_POINTS {
        return None;
    }
    let mut out = edit.clone();
    out.curve.points = pairs;
    Some(out)
}

/// The words a step from `before` to `after` is recorded under.
pub fn describe(before: &MonoEdit, after: &MonoEdit) -> Option<String> {
    panel::describe(before, after)
}
