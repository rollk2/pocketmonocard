//! The editor's modules (§5039), as Snapseed has them: tiles grouped by
//! the kind of result, each opened full screen over the picture. A
//! module places the develop's own controls (`panels`, `expand`,
//! `frame`), set by their ids as before, and may name one so it reads
//! on its own; moving a control into a module changes neither what it
//! does nor what an edit means (§5038).
//!
//! Copyright (C) 2026 rollk2. GPL-3.0-or-later.

use std::collections::HashMap;

use greycard_edit::Edit;
use greycard_edit::geometry::Crop;

use crate::panels::{self, RowInfo, Value};

/// What a module holds, in order.
pub enum Item {
    /// A control by id, with a name of the module's own or its own.
    Row(&'static str, Option<&'static str>),
    /// A section shut until opened, everything after it to the next
    /// section in it.
    Fold(&'static str, &'static str),
    /// A section always open.
    Heading(&'static str, &'static str),
}

use Item::{Fold, Heading, Row};

/// How a module is drawn: from its rows, or with a tool of the app's
/// on the picture as well.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Rows,
    Crop,
    Local,
    Heal,
    /// The looks, the film's and those imported (§5046).
    Film,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Rows => "rows",
            Kind::Crop => "crop",
            Kind::Local => "local",
            Kind::Heal => "heal",
            Kind::Film => "film",
        }
    }
}

pub struct Module {
    pub name: &'static str,
    pub title: &'static str,
    pub group: &'static str,
    pub kind: Kind,
    pub items: &'static [Item],
}

/// A module as the app lists it.
#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct ModuleInfo {
    pub name: String,
    pub title: String,
    /// The tiles' group: FRAME, LIGHT, TEXTURE, RETOUCH, LOOK, MORE.
    pub group: String,
    /// `rows`, or `crop`, `local`, `heal` for a tool on the picture.
    pub kind: String,
}

/// A module that changes the open picture, with a line of its values.
#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct AppliedInfo {
    pub name: String,
    pub title: String,
    pub summary: String,
}

/// The modules, in the tiles' order.
pub const MODULES: &[Module] = &[
    Module {
        name: "crop",
        title: "Crop",
        group: "FRAME",
        kind: Kind::Crop,
        items: &[Row("frame.aspect", None), Row("frame.angle", None)],
    },
    Module {
        name: "borders",
        title: "Borders",
        group: "FRAME",
        kind: Kind::Rows,
        items: &[
            Row("expand.ratio", None),
            Row("expand.all", None),
            Row("expand.top", None),
            Row("expand.bottom", None),
            Row("expand.left", None),
            Row("expand.right", None),
            Row("expand.level", Some("Canvas")),
        ],
    },
    Module {
        name: "light",
        title: "Light",
        group: "LIGHT",
        kind: Kind::Rows,
        items: &[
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
    },
    Module {
        name: "curve",
        title: "Curve",
        group: "LIGHT",
        kind: Kind::Rows,
        items: &[
            Row("curve.preset", None),
            Row("curve", None),
            Fold("fold.levels", "Levels"),
            Row("curve.in-black", None),
            Row("curve.in-white", None),
            Row("curve.out-black", None),
            Row("curve.out-white", None),
        ],
    },
    Module {
        name: "vignette",
        title: "Vignette",
        group: "LIGHT",
        kind: Kind::Rows,
        items: &[
            Row("vignette.amount", None),
            Row("vignette.midpoint", None),
            Row("vignette.feather", None),
            Row("vignette.roundness", None),
        ],
    },
    Module {
        name: "detail",
        title: "Detail",
        group: "TEXTURE",
        kind: Kind::Rows,
        items: &[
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
    },
    Module {
        name: "grain",
        title: "Grain",
        group: "TEXTURE",
        kind: Kind::Rows,
        items: &[
            Row("grain.amount", Some("Grain amount")),
            Row("grain.size", Some("Grain size")),
            Row("grain.roughness", None),
            Row("grain.iso", None),
        ],
    },
    Module {
        name: "local",
        title: "Local",
        group: "RETOUCH",
        kind: Kind::Local,
        items: &[],
    },
    Module {
        name: "heal",
        title: "Heal",
        group: "RETOUCH",
        kind: Kind::Heal,
        items: &[],
    },
    Module {
        name: "film",
        title: "Film",
        group: "LOOK",
        kind: Kind::Film,
        items: &[],
    },
    Module {
        name: "toning",
        title: "Toning",
        group: "LOOK",
        kind: Kind::Rows,
        items: &[
            Row("toning.preset", Some("Preset")),
            Heading("heading.split", "Split toning"),
            Row("toning.hue", None),
            Row("toning.amount", None),
            Row("toning.high-hue", None),
            Row("toning.high-amount", None),
            Row("toning.low-hue", None),
            Row("toning.low-amount", None),
            Row("toning.balance", None),
            Fold("fold.baths", "Toner baths"),
            Row("toning.selenium", None),
            Row("toning.sepia", None),
            Row("toning.gold", None),
            Row("toning.blue", None),
            Row("toning.copper", None),
            Row("toning.vanadium", None),
        ],
    },
    Module {
        name: "solarize",
        title: "Solarize",
        group: "LOOK",
        kind: Kind::Rows,
        items: &[
            Row("solarize.kind", None),
            Row("solarize.strength", Some("Solarize strength")),
        ],
    },
    Module {
        name: "advanced",
        title: "Advanced",
        group: "MORE",
        kind: Kind::Rows,
        items: &[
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
    },
];

/// The modules in the order the develop applies them: the raw's and the
/// repairs first, the light and the curve, the masks, the frame, then
/// the finish (vignette, solarize, grain, the print's colour) and the
/// borders last.
pub const ORDER: &[&str] = &[
    "advanced", "heal", "detail", "light", "curve", "local", "film", "crop", "vignette",
    "solarize", "grain", "toning", "borders",
];

pub fn module(name: &str) -> Option<&'static Module> {
    MODULES.iter().find(|m| m.name == name)
}

pub fn modules() -> Vec<ModuleInfo> {
    MODULES
        .iter()
        .map(|m| ModuleInfo {
            name: m.name.into(),
            title: m.title.into(),
            group: m.group.into(),
            kind: m.kind.name().into(),
        })
        .collect()
}

/// Every control of the develop over `edit`, by id: the panels', the
/// expand's, the frame's.
fn controls(edit: &Edit) -> HashMap<String, RowInfo> {
    let mono = edit.mono.as_deref().cloned().unwrap_or_default();
    panels::DEVELOP
        .iter()
        .chain(panels::FINISH.iter().map(|(p, _)| p))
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

/// Module `name`'s rows over `edit`: its controls the develop has, named
/// as the module names them, and its sections, one with nothing under it
/// left out. None for a module of the app's own or not known.
pub fn rows(name: &str, edit: &Edit) -> Vec<RowInfo> {
    let Some(m) = module(name) else {
        return Vec::new();
    };
    let all = controls(edit);
    let placed: Vec<RowInfo> = m
        .items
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

/// Whether two readings of a control hold the same setting.
fn same(a: &RowInfo, b: &RowInfo) -> bool {
    match a.kind.as_str() {
        "slider" => (a.value - b.value).abs() <= a.step.abs().max(1e-6) * 0.5,
        "toggle" => a.on == b.on,
        "choice" => a.current == b.current,
        "curve" => a.points == b.points,
        "scales" => a.values == b.values,
        _ => true,
    }
}

/// A slider's value as the app shows it, signed where it goes both ways.
pub fn shown(r: &RowInfo) -> String {
    let v = r.value * r.scale;
    let sign = if r.min < 0.0 && v > 0.0 { "+" } else { "" };
    format!("{sign}{v:.*}{}", r.places as usize, r.unit)
}

/// The controls of module `name` set otherwise in `edit` than in `start`,
/// as "Label value".
fn changed(name: &str, edit: &Edit, start: &Edit) -> Vec<String> {
    let before: HashMap<String, RowInfo> = rows(name, start)
        .into_iter()
        .map(|r| (r.id.clone(), r))
        .collect();
    rows(name, edit)
        .into_iter()
        .filter(|r| before.get(&r.id).is_some_and(|b| !same(r, b)))
        .map(|r| match r.kind.as_str() {
            "slider" => format!("{} {}", r.label, shown(&r)),
            "toggle" => format!("{} {}", r.label, if r.on { "on" } else { "off" }),
            // A choice the edit's values match no option of: its own.
            "choice" if r.current.is_empty() => format!("{} custom", r.label),
            "choice" => format!("{} {}", r.label, r.current),
            _ => format!("{} edited", r.label),
        })
        .collect()
}

/// The line a module that changes `edit` from `start` is listed with;
/// none for one that changes nothing.
pub fn summary(name: &str, edit: &Edit, start: &Edit) -> Option<String> {
    let m = module(name)?;
    let words: Vec<String> = match m.kind {
        Kind::Local => {
            let n = edit.adjustments.len();
            if edit.adjustments != start.adjustments {
                vec![format!("{n} mask{}", if n == 1 { "" } else { "s" })]
            } else {
                Vec::new()
            }
        }
        Kind::Heal => {
            let n = edit.retouch.patches.len();
            if edit.retouch != start.retouch {
                vec![format!("{n} patch{}", if n == 1 { "" } else { "es" })]
            } else {
                Vec::new()
            }
        }
        Kind::Crop => {
            if edit.geometry == start.geometry {
                Vec::new()
            } else {
                let mut w = changed(name, edit, start);
                if edit.geometry.crop != start.geometry.crop && w.is_empty() {
                    w.push("Cropped".into());
                }
                w
            }
        }
        Kind::Film => {
            let look = |e: &Edit| {
                e.mono
                    .as_deref()
                    .map(|m| (m.look.name.clone(), m.look.strength))
            };
            match (look(edit), look(start)) {
                (now, then) if now == then => Vec::new(),
                (Some((name, _)), _) if name.is_empty() => vec!["None".into()],
                (Some((name, strength)), _) => vec![format!("{name} {:.0} %", strength * 100.0)],
                _ => Vec::new(),
            }
        }
        Kind::Rows => changed(name, edit, start),
    };
    if words.is_empty() {
        return None;
    }
    let mut line = words.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
    if words.len() > 3 {
        line.push_str(", …");
    }
    Some(line)
}

/// The modules that change `edit` from `start`, in the develop's order.
pub fn applied(edit: &Edit, start: &Edit) -> Vec<AppliedInfo> {
    ORDER
        .iter()
        .filter_map(|n| {
            let m = module(n)?;
            Some(AppliedInfo {
                name: m.name.into(),
                title: m.title.into(),
                summary: summary(n, edit, start)?,
            })
        })
        .collect()
}

/// `edit` with module `name` set as it is in `source`: its controls
/// one by one by id (the choices and switches first, which may free a
/// slider), its masks, its patches, or its geometry. What a removed
/// module is (`source` the start), and what a pasted one is.
pub fn transfer(
    name: &str,
    edit: &Edit,
    source: &Edit,
    size: (f32, f32),
    camera: Option<Crop>,
) -> Edit {
    let Some(m) = module(name) else {
        return edit.clone();
    };
    match m.kind {
        Kind::Local => {
            return Edit {
                adjustments: source.adjustments.clone(),
                ..edit.clone()
            };
        }
        Kind::Heal => {
            return Edit {
                retouch: source.retouch.clone(),
                ..edit.clone()
            };
        }
        Kind::Crop => {
            return Edit {
                geometry: source.geometry.clone(),
                ..edit.clone()
            };
        }
        // A look is taken off and put on by its definition, which the
        // engine holds (`Engine::transfer`, §5046).
        Kind::Film => return edit.clone(),
        Kind::Rows => {}
    }
    let mut from = rows(name, source);
    let rank = |r: &RowInfo| match r.kind.as_str() {
        "choice" => 0,
        "toggle" => 1,
        _ => 2,
    };
    from.sort_by_key(rank);
    let mut out = edit.clone();
    for r in from {
        let mono = out.mono.as_deref().cloned().unwrap_or_default();
        let next = match r.kind.as_str() {
            "slider" | "toggle" | "choice" => {
                let value = match r.kind.as_str() {
                    "slider" => Value::Number { value: r.value },
                    "toggle" => Value::Switch { on: r.on },
                    _ => Value::Choice {
                        name: r.current.clone(),
                    },
                };
                if crate::frame::owns(&r.id) {
                    out = crate::frame::applied(&out, &r.id, &value, size, camera).unwrap_or(out);
                    continue;
                }
                if crate::expand::owns(&r.id) {
                    crate::expand::applied(&mono, &r.id, &value)
                } else {
                    panels::applied(&mono, &r.id, &value)
                }
            }
            "curve" => panels::with_curve(&mono, &r.points),
            "scales" => panels::with_scales(&mono, &r.values),
            _ => None,
        };
        if let Some(mono) = next {
            out.mono = Some(Box::new(mono));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every control the develop's panels, the expand and the frame have
    /// is in one module, once; and every control a module names is one
    /// of them.
    #[test]
    fn every_control_is_placed_once() {
        let edit = Edit::default();
        let all = controls(&edit);
        let mut seen: HashMap<&str, usize> = HashMap::new();
        for m in MODULES {
            for item in m.items {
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
        // Every module is in the develop's order once.
        for m in MODULES {
            assert_eq!(
                ORDER.iter().filter(|n| **n == m.name).count(),
                1,
                "{}",
                m.name
            );
        }
    }

    #[test]
    fn a_module_names_its_controls_and_keeps_their_values() {
        let edit = Edit::default();
        let detail = rows("detail", &edit);
        let strength: Vec<&str> = detail
            .iter()
            .filter(|r| r.id.ends_with(".strength"))
            .map(|r| r.label.as_str())
            .collect();
        assert_eq!(strength, ["Sharpen strength", "Denoise strength"]);
        for m in MODULES {
            let rows = rows(m.name, &edit);
            let mut labels: Vec<&str> = rows
                .iter()
                .filter(|r| r.kind != "fold" && r.kind != "heading")
                .map(|r| r.label.as_str())
                .collect();
            labels.sort();
            let n = labels.len();
            labels.dedup();
            assert_eq!(labels.len(), n, "{} has two controls named alike", m.name);
        }
        let mono = mono_core::MonoEdit::default();
        let basic = panels::rows("mono-basic", &mono);
        let a = basic.iter().find(|r| r.id == "basic.exposure").unwrap();
        let b = rows("light", &edit)
            .into_iter()
            .find(|r| r.id == "basic.exposure")
            .unwrap();
        assert_eq!(*a, b);
        assert!(rows("local", &edit).is_empty() && rows("nothing", &edit).is_empty());
        let groups: Vec<&str> = MODULES.iter().map(|m| m.group).collect();
        assert_eq!(groups.first(), Some(&"FRAME"));
        assert_eq!(groups.last(), Some(&"MORE"));
    }

    fn set(edit: &Edit, id: &str, value: Value) -> Edit {
        let mono = edit.mono.as_deref().cloned().unwrap_or_default();
        Edit {
            mono: Some(Box::new(panels::applied(&mono, id, &value).unwrap())),
            ..edit.clone()
        }
    }

    #[test]
    fn the_modules_applied_are_listed_in_the_develops_order_and_removed() {
        let start = Edit {
            mono: Some(Box::default()),
            ..Edit::default()
        };
        assert!(applied(&start, &start).is_empty());
        let edit = set(&start, "vignette.amount", Value::Number { value: -0.6 });
        let edit = set(&edit, "basic.exposure", Value::Number { value: 0.35 });
        let edit = set(&edit, "basic.contrast", Value::Number { value: 12.0 });
        let edit = set(
            &edit,
            "denoise.mode",
            Value::Choice {
                name: "Wavelet".into(),
            },
        );
        let list = applied(&edit, &start);
        let names: Vec<&str> = list.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(names, ["detail", "light", "vignette"]);
        let light = &list[1].summary;
        assert!(light.starts_with("Exposure +0.35"), "{light}");
        assert!(light.contains("Contrast"), "{light}");
        assert!(
            list[0].summary.contains("Denoise Wavelet"),
            "{}",
            list[0].summary
        );
        // Removed: back to the start, the others kept.
        let size = (6000.0, 4000.0);
        let without = transfer("light", &edit, &start, size, None);
        let names: Vec<String> = applied(&without, &start)
            .into_iter()
            .map(|a| a.name)
            .collect();
        assert_eq!(names, ["detail", "vignette"]);
        let none = transfer("detail", &without, &start, size, None);
        let none = transfer("vignette", &none, &start, size, None);
        assert_eq!(none.mono, start.mono);
        // Pasted: a module of one edit onto another.
        let pasted = transfer("light", &start, &edit, size, None);
        let names: Vec<String> = applied(&pasted, &start)
            .into_iter()
            .map(|a| a.name)
            .collect();
        assert_eq!(names, ["light"]);
    }
}
