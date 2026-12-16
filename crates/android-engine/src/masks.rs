//! Local adjustments (§5015): the edit's masks, a linear or a radial
//! gradient made and moved by its handles, with Monocard's own mask
//! controls (`mono_ui::panel::MASK_ROWS`). The masks are the edit's
//! (`Edit::adjustments`), each with its mono adjustment (`MonoLocal`),
//! which the CPU finish and the viewport's shader both apply.
//!
//! Copyright (C) 2026 rollk2. GPL-3.0-or-later.

use std::collections::BTreeSet;

use greycard_edit::mask::{Component, Shape};
use greycard_edit::{Adjustment, Edit, Mask};
use mono_core::MonoLocal;
use mono_ui::panel;

use crate::curve::{CurvePoint, from_pairs};
use crate::panels::{RowInfo, Value};

/// The kinds of mask the app makes.
pub const KINDS: [&str; 3] = ["Linear", "Radial", "Brush"];

/// A point of the GPU view, in its pixels.
#[derive(uniffi::Record, Debug, Clone, Copy, PartialEq)]
pub struct ViewPoint {
    pub x: f32,
    pub y: f32,
}

/// One mask as the app lists it: its handles on the view where it is up,
/// in the shape's own order (`Shape::handles`).
#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct MaskInfo {
    pub index: u32,
    pub name: String,
    pub kind: String,
    pub handles: Vec<ViewPoint>,
}

/// A new mask of `kind` on a picture `aspect` high for its width: a
/// linear gradient over the top of the frame, as a sky wants, or an
/// ellipse in its middle; Monocard's mask adjustment, nothing yet moved.
pub fn new_mask(edit: &Edit, kind: &str, aspect: f32) -> Option<Adjustment> {
    let shape = match kind {
        "Linear" => Shape::Linear {
            from: [0.5, 0.15 * aspect],
            to: [0.5, 0.45 * aspect],
        },
        "Radial" => Shape::Radial {
            center: [0.5, 0.5 * aspect],
            radius: [0.25, 0.25],
            angle: 0.0,
            feather: 0.5,
        },
        // Nothing painted yet: the brush's strokes are the app's (§5016).
        "Brush" => Shape::Brush {
            strokes: Vec::new(),
        },
        _ => return None,
    };
    let mask = Mask {
        components: vec![Component {
            shape,
            ..Component::default()
        }],
        ..Mask::default()
    };
    let id = edit.next_id();
    Some(Adjustment {
        id,
        name: Adjustment::new_name(&mask, id),
        mask,
        mono: Some(Box::new(MonoLocal::default())),
        ..Adjustment::default()
    })
}

/// The shape a mask is moved by: its first one.
pub fn shape(a: &Adjustment) -> Option<&Shape> {
    a.mask.components.first().map(|c| &c.shape)
}

/// `a` with handle `handle` of its shape at `p`, in the masks' units.
pub fn dragged(a: &Adjustment, handle: usize, p: (f32, f32)) -> Option<Adjustment> {
    let mut out = a.clone();
    let c = out.mask.components.first_mut()?;
    c.shape = c.shape.dragged(handle, p);
    Some(out)
}

/// The mask adjustment's controls, every fold open.
pub fn rows(local: &MonoLocal) -> Vec<RowInfo> {
    let open: BTreeSet<String> = ["mask-zones", "mask-curve"]
        .into_iter()
        .map(String::from)
        .collect();
    panel::mask_rows(local, &open)
        .into_iter()
        .filter(|r| ["slider", "toggle", "choice", "curve", "fold", "heading"].contains(&r.kind))
        .map(|r| RowInfo {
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
            options: r.options.iter().map(|o| o.to_string()).collect(),
            enabled: r.enabled,
            points: if r.kind == "curve" {
                from_pairs(&local.curve.points)
            } else {
                Vec::new()
            },
            values: Vec::new(),
        })
        .collect()
}

/// `local` with control `id` at `value`; none for one it does not take.
pub fn applied(local: &MonoLocal, id: &str, value: &Value) -> Option<MonoLocal> {
    let mut out = local.clone();
    let set = match value {
        Value::Number { value } => panel::Value::Number(*value),
        Value::Switch { on } => panel::Value::Switch(*on),
        Value::Choice { name } => panel::Value::Choice(name),
    };
    panel::set_mask(id, &mut out, set).then_some(out)
}

/// `local` with its curve through `points`, tidied as the global one is.
pub fn with_curve(local: &MonoLocal, points: &[CurvePoint]) -> Option<MonoLocal> {
    let tidied = crate::panels::with_curve(&mono_core::MonoEdit::default(), points)?;
    let mut out = local.clone();
    out.curve.points = tidied.curve.points;
    Some(out)
}

/// The words a step on mask `a` is recorded under.
pub fn describe(a: &Adjustment, before: &MonoLocal, after: &MonoLocal) -> Option<String> {
    panel::describe_mask(before, after).map(|w| format!("{}: {w}", a.name))
}

/// `a`, a brush mask, with `stroke` painted after its strokes; none for a
/// mask that is not a brush.
pub fn painted(a: &Adjustment, stroke: &greycard_edit::brush::Stroke) -> Option<Adjustment> {
    let mut out = a.clone();
    match &mut out.mask.components.first_mut()?.shape {
        Shape::Brush { strokes } => strokes.push(stroke.clone()),
        _ => return None,
    }
    Some(out)
}
