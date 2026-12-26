use super::*;
use greycard_core::testing::remove_dir_retry;
use mono_core::MonoLocal;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("android-engine-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn street(known: &[Look]) -> String {
    known
        .iter()
        .find(|l| l.name == "Street")
        .expect("a built-in Street look")
        .name
        .clone()
}

#[test]
fn the_controls_an_edit_stands_at_change_nothing() {
    let known = looks::builtin();
    let edit = MonoEdit::default();
    let controls = Controls::of(&edit, &known);
    assert_eq!(controls.look, None);
    assert_eq!(controls.applied(&edit, &known), edit);
}

#[test]
fn exposure_and_contrast_are_set_and_held_to_the_panels_ranges() {
    let known = looks::builtin();
    let edit = MonoEdit::default();
    let moved = Controls {
        exposure: 7.0,
        contrast: -30.0,
        ..Controls::of(&edit, &known)
    }
    .applied(&edit, &known);
    assert_eq!(moved.basic.exposure, 5.0);
    assert_eq!(moved.basic.contrast, -30.0);
}

#[test]
fn a_look_goes_on_at_its_strength_moves_and_comes_off_to_the_edit_before() {
    let known = looks::builtin();
    let edit = MonoEdit::default();
    let name = street(&known);
    let on = Controls {
        look: Some(name.clone()),
        look_strength: 0.5,
        ..Controls::of(&edit, &known)
    }
    .applied(&edit, &known);
    let read = Controls::of(&on, &known);
    assert_eq!(read.look.as_deref(), Some(name.as_str()));
    assert_eq!(read.look_strength, 0.5);
    assert_ne!(on, edit);

    let full = Controls {
        look_strength: 1.0,
        ..read.clone()
    }
    .applied(&on, &known);
    assert_eq!(Controls::of(&full, &known).look_strength, 1.0);

    let off = Controls { look: None, ..read }.applied(&full, &known);
    assert_eq!(Controls::of(&off, &known).look, None);
    assert_eq!(off.local_contrast, edit.local_contrast);
    assert_eq!(off.display, edit.display);
}

#[test]
fn a_moved_exposure_stays_over_a_look_put_on_after_it() {
    let known = looks::builtin();
    let edit = MonoEdit::default();
    let brighter = Controls {
        exposure: 1.0,
        ..Controls::of(&edit, &known)
    }
    .applied(&edit, &known);
    let looked = Controls {
        look: Some(street(&known)),
        ..Controls::of(&brighter, &known)
    }
    .applied(&brighter, &known);
    assert_eq!(looked.basic.exposure, 1.0);
}

#[test]
fn a_documents_sidecar_is_named_by_its_key_alone() {
    let edits = Path::new("/edits");
    let a = sidecar_path(edits, "content://media/1");
    assert_eq!(a, sidecar_path(edits, "content://media/1"));
    assert_ne!(a, sidecar_path(edits, "content://media/2"));
    assert_eq!(a.parent(), Some(edits));
    assert_eq!(
        a.extension().and_then(|e| e.to_str()),
        Some(greycard_core::brand::SIDECAR_EXT)
    );
}

#[test]
fn a_sidecar_written_in_the_apps_folder_reads_back_with_its_history() {
    let dir = scratch("sidecar");
    let path = sidecar_path(&dir, "content://media/1");
    let start = Edit {
        mono: Some(Box::default()),
        ..Edit::default()
    };
    let mut sidecar = Sidecar::starting_at(&start);
    let mut moved = MonoEdit::default();
    moved.basic.exposure = 1.0;
    let edit = Edit {
        mono: Some(Box::new(moved)),
        ..start.clone()
    };
    assert!(sidecar.record(edit.clone()));
    sidecar.write_to(&path).unwrap();

    let mut read = Sidecar::read(&path, &start).unwrap();
    assert_eq!(read.current().mono, edit.mono);
    assert!(read.undo());
    assert_eq!(read.current().mono, start.mono);
    remove_dir_retry(&dir);
}

#[test]
fn a_panic_under_the_lock_lets_the_frame_go_and_the_engine_on() {
    let dir = scratch("poison");
    let sub = |n: &str| dir.join(n).to_string_lossy().into_owned();
    let engine = Engine::new(Dirs {
        config: sub("config"),
        cache: sub("cache"),
        data: sub("data"),
        edits: sub("edits"),
    })
    .unwrap();
    let poisoner = engine.clone();
    let _ = std::thread::spawn(move || {
        let _held = poisoner.open.lock().unwrap();
        panic!("a call that dies under the lock");
    })
    .join();
    assert!(engine.open.is_poisoned());
    assert!(matches!(engine.picture(), Err(EngineError::NotOpen)));
    assert!(!engine.open.is_poisoned());
    remove_dir_retry(&dir);
}

#[test]
fn the_develops_panels_are_monocards_less_the_look_the_film_and_the_print() {
    let names: Vec<String> = panels::panels().into_iter().map(|p| p.name).collect();
    assert_eq!(names, panels::DEVELOP);
}

#[test]
fn the_finish_panel_sets_the_vignette_after_detail() {
    let at = |n: &str| panels::DEVELOP.iter().position(|p| *p == n).unwrap();
    assert_eq!(at("mono-finish"), at("mono-detail") + 1);
    let rows = panels::rows("mono-finish", &MonoEdit::default());
    let amount = rows.iter().find(|r| r.id == "vignette.amount").unwrap();
    assert_eq!(amount.kind, "slider");
    let set = panels::applied(
        &MonoEdit::default(),
        "vignette.amount",
        &Value::Number { value: -40.0 },
    )
    .unwrap();
    assert_eq!(set.vignette.amount, -40.0);
    assert!(rows.iter().any(|r| r.id == "solarize.kind"));
}

#[test]
fn the_basic_panel_has_exposure_at_the_desktops_range_and_no_view_control() {
    let rows = panels::rows("mono-basic", &MonoEdit::default());
    let exposure = rows.iter().find(|r| r.id == "basic.exposure").unwrap();
    assert_eq!(exposure.kind, "slider");
    assert_eq!((exposure.min, exposure.max), (-5.0, 5.0));
    assert!(rows.iter().all(|r| r.kind != "button" && r.kind != "looks"));
    let light = panels::rows("mono-light", &MonoEdit::default());
    assert!(light.iter().all(|r| !r.label.starts_with("Zone view")));
    assert!(panels::rows("mono-look", &MonoEdit::default()).is_empty());
}

#[test]
fn no_section_title_stands_alone_or_last() {
    for name in panels::DEVELOP {
        let rows = panels::rows(name, &MonoEdit::default());
        let title = |r: &RowInfo| r.kind == "fold" || r.kind == "heading";
        assert!(!rows.last().is_some_and(title), "{name}");
        assert!(
            rows.windows(2).all(|w| !(title(&w[0]) && title(&w[1]))),
            "{name}"
        );
    }
}

#[test]
fn the_learned_denoisers_are_neither_offered_nor_taken() {
    let rows = panels::rows("mono-detail", &MonoEdit::default());
    let denoise = rows.iter().find(|r| r.id == "denoise.mode").unwrap();
    assert_eq!(denoise.options, ["Off", "Profiled", "Wavelet"]);
    let fast = Value::Choice {
        name: "Fast".into(),
    };
    assert_eq!(
        panels::applied(&MonoEdit::default(), "denoise.mode", &fast),
        None
    );
    let wavelet = Value::Choice {
        name: "Wavelet".into(),
    };
    assert!(panels::applied(&MonoEdit::default(), "denoise.mode", &wavelet).is_some());
}

#[test]
fn a_control_is_set_by_id_held_to_its_range_and_an_unknown_one_refused() {
    let edit = MonoEdit::default();
    let set = |id: &str, v: f32| panels::applied(&edit, id, &Value::Number { value: v });
    assert_eq!(set("basic.exposure", 9.0).unwrap().basic.exposure, 5.0);
    assert_eq!(set("basic.blacks", -20.0).unwrap().basic.blacks, -20.0);
    assert_eq!(set("no.such", 1.0), None);
    let moved = set("basic.exposure", 0.5).unwrap();
    assert!(panels::describe(&edit, &moved).is_some());
}

#[test]
fn a_point_shown_turned_is_found_on_the_picture_before_the_turn() {
    use greycard_core::raw::Orientation::*;
    let p = Point { x: 0.2, y: 0.1 };
    let at = |o| {
        let q = loupe::unturned(p, o);
        ((q.x * 10.0).round() as i32, (q.y * 10.0).round() as i32)
    };
    assert_eq!(at(Normal), (2, 1));
    assert_eq!(at(Rotate180), (8, 9));
    assert_eq!(at(Rotate270), (9, 2));
    assert_eq!(at(Rotate90), (1, 8));
    assert_eq!(at(FlipHorizontal), (8, 1));
}

#[test]
fn the_loupes_middle_is_cut_from_its_margin() {
    let side = loupe::SIDE as u32 + 2 * loupe::MARGIN as u32;
    let rgb: Vec<u8> = (0..side * side)
        .flat_map(|i| {
            let (x, y) = (i % side, i / side);
            [x as u8, y as u8, 0]
        })
        .collect();
    let (w, h, cut) = loupe::cut(&rgb, side, side);
    assert_eq!((w, h), (loupe::SIDE as u32, loupe::SIDE as u32));
    assert_eq!(cut.len(), (w * h * 3) as usize);
    assert_eq!(&cut[..2], &[loupe::MARGIN as u8, loupe::MARGIN as u8]);
}

#[test]
fn the_curve_row_carries_its_points_and_its_editor_is_the_desktops() {
    let rows = panels::rows("mono-basic", &MonoEdit::default());
    let row = rows
        .iter()
        .find(|r| r.kind == "curve")
        .expect("a curve row");
    assert_eq!(row.points.len(), MonoEdit::default().curve.points.len());
    let line = vec![CurvePoint { x: 0.0, y: 0.0 }, CurvePoint { x: 1.0, y: 1.0 }];
    let pressed = curve::curve_press(line.clone(), 0.5, 0.7);
    assert_eq!((pressed.index, pressed.points.len()), (Some(1), 3));
    let moved = curve::curve_move(pressed.points.clone(), 1, 0.4, 0.6);
    assert_eq!(moved[1], CurvePoint { x: 0.4, y: 0.6 });
    assert_eq!(
        curve::curve_remove(moved.clone(), 0.0, 0.0),
        None,
        "an end stays"
    );
    assert_eq!(curve::curve_remove(moved, 0.4, 0.6), Some(line.clone()));
    let samples = curve::curve_line(line.clone(), 5);
    assert_eq!(samples, [0.0, 0.25, 0.5, 0.75, 1.0]);
    let set = panels::with_curve(&MonoEdit::default(), &pressed.points).unwrap();
    assert_eq!(set.curve.points.len(), 3);
    let backwards = [line[1], line[0]];
    let tidied = panels::with_curve(&MonoEdit::default(), &backwards).unwrap();
    assert_eq!(tidied.curve.points, [[0.0, 0.0], [1.0, 1.0]]);
    // A press at the left edge, away from the first point, takes that
    // point: there is no room for another on its input (mono-ui's press,
    // §5026).
    let edge = curve::curve_press(line.clone(), 0.0, 0.5);
    assert_eq!((edge.index, edge.points.len()), (Some(0), 2));
    // A curve handed in with two points on one input all the same (a
    // build before that fix): the first kept, inputs apart.
    let doubled = vec![
        CurvePoint { x: 0.0, y: 0.5 },
        CurvePoint { x: 0.0, y: 0.0 },
        CurvePoint { x: 1.0, y: 1.0 },
    ];
    let kept = panels::with_curve(&MonoEdit::default(), &doubled).unwrap();
    assert_eq!(kept.curve.points, [[0.0, 0.5], [1.0, 1.0]]);
    assert!(kept.curve.points.windows(2).all(|w| w[0][0] < w[1][0]));
    assert_eq!(panels::with_curve(&MonoEdit::default(), &line[..1]), None);
}

#[test]
fn an_edit_is_known_by_its_key_and_forgotten_with_its_document() {
    let dir = scratch("forget");
    let sub = |n: &str| dir.join(n).to_string_lossy().into_owned();
    let engine = Engine::new(Dirs {
        config: sub("config"),
        cache: sub("cache"),
        data: sub("data"),
        edits: sub("edits"),
    })
    .unwrap();
    let key = "content://media/external/images/media/7".to_string();
    assert!(!engine.has_edit(key.clone()));
    let start = Edit {
        mono: Some(Box::default()),
        ..Edit::default()
    };
    let mut sidecar = Sidecar::starting_at(&start);
    let mut brighter = MonoEdit::default();
    brighter.basic.exposure = 1.0;
    assert!(sidecar.record(Edit {
        mono: Some(Box::new(brighter)),
        ..start.clone()
    }));
    sidecar
        .write_to(&sidecar_path(Path::new(&sub("edits")), &key))
        .unwrap();
    assert!(engine.has_edit(key.clone()));
    engine.forget(key.clone()).unwrap();
    assert!(!engine.has_edit(key.clone()));
    engine.forget(key).unwrap();
    remove_dir_retry(&dir);
}

#[test]
fn a_pinch_keeps_the_point_under_the_fingers_and_the_picture_on_the_view() {
    // A 6000 by 4000 frame fitted to a 1000 by 1000 view: a sixth.
    let (fit, size, screen) = (1000.0 / 6000.0, (6000.0, 4000.0), (1000.0, 1000.0));
    let middle = (3000.0, 2000.0);
    let focus = (300.0, -200.0);
    let (zoom, center) = view::zoomed_about(fit, 1.0, middle, 2.0, focus, (0.0, 0.0));
    assert_eq!(zoom, 2.0);
    let under =
        |zoom: f32, c: (f32, f32)| (c.0 + focus.0 / (fit * zoom), c.1 + focus.1 / (fit * zoom));
    let (a, b) = (under(1.0, middle), under(zoom, center));
    assert!((a.0 - b.0).abs() < 1e-2 && (a.1 - b.1).abs() < 1e-2);
    // Held to four view pixels a frame pixel at most, and fitted at least.
    let (most, _) = view::zoomed_about(fit, 1.0, middle, 100.0, (0.0, 0.0), (0.0, 0.0));
    assert_eq!(most * fit, view::MOST_ZOOM);
    let (least, _) = view::zoomed_about(fit, 2.0, middle, 0.1, (0.0, 0.0), (0.0, 0.0));
    assert_eq!(least, 1.0);
    // A drag past the edge is held there; a frame smaller than the view
    // along an axis is centred on it.
    let z = fit * 4.0;
    assert_eq!(view::held((-500.0, 2000.0), z, size, screen).0, 750.0);
    assert_eq!(
        view::held((3000.0, 9000.0), z, size, screen).1,
        4000.0 - 750.0
    );
    assert_eq!(
        view::held((10.0, 10.0), fit, size, screen),
        (3000.0, 2000.0)
    );
}

#[test]
fn a_new_gradient_is_monocards_and_its_handles_move_it() {
    let edit = Edit::default();
    let linear = masks::new_mask(&edit, "Linear", 2.0 / 3.0).unwrap();
    assert!(
        linear.mono.is_some(),
        "a mask does nothing on mono without its adjustment"
    );
    assert_eq!(linear.id, edit.next_id());
    assert_eq!(masks::shape(&linear).unwrap().handles().len(), 3);
    let radial = masks::new_mask(&edit, "Radial", 2.0 / 3.0).unwrap();
    assert_eq!(masks::shape(&radial).unwrap().handles().len(), 5);
    assert!(masks::new_mask(&edit, "Brush", 1.0).is_some());
    assert!(masks::new_mask(&edit, "Spray", 1.0).is_none());
    let moved = masks::dragged(&radial, 0, (0.3, 0.2)).unwrap();
    assert_eq!(masks::shape(&moved).unwrap().handles()[0], (0.3, 0.2));
}

#[test]
fn a_masks_controls_are_monocards_and_set_by_id() {
    let local = MonoLocal::default();
    let rows = masks::rows(&local);
    let exposure = rows.iter().find(|r| r.id == "mask.exposure").unwrap();
    assert_eq!((exposure.min, exposure.max), (-4.0, 4.0));
    assert!(rows.iter().any(|r| r.kind == "curve"));
    let darker = masks::applied(&local, "mask.exposure", &Value::Number { value: -1.0 }).unwrap();
    assert_eq!(darker.exposure, -1.0);
    assert!(masks::applied(&local, "no.such", &Value::Number { value: 1.0 }).is_none());
}

#[test]
fn the_contrast_equalizers_curve_by_scale_is_drawn_and_set_as_the_desktops() {
    let rows = panels::rows("mono-detail", &MonoEdit::default());
    let row = rows
        .iter()
        .find(|r| r.kind == "scales")
        .expect("the scales row");
    assert_eq!(row.id, "eq.scales");
    assert_eq!(row.values, vec![0.0; mono_ui::panel::SCALES]);
    assert!(
        rows.iter()
            .filter(|r| r.kind != "scales")
            .all(|r| r.values.is_empty())
    );

    let mut values = vec![0.0; mono_ui::panel::SCALES];
    values[2] = 30.0;
    values[5] = -250.0;
    let set = panels::with_scales(&MonoEdit::default(), &values).unwrap();
    let mut desktop = MonoEdit::default();
    mono_ui::panel::set_scale(&mut desktop, 2, 30.0);
    mono_ui::panel::set_scale(&mut desktop, 5, -250.0);
    assert_eq!(set, desktop, "as the desktop's editor, held to -100");
    assert_eq!(set.contrast_eq.scales[5], -100.0);
    let shown = panels::rows("mono-detail", &set);
    assert_eq!(
        shown.iter().find(|r| r.kind == "scales").unwrap().values,
        set.contrast_eq.scales
    );
    assert_eq!(
        mono_ui::panel::describe(&MonoEdit::default(), &set).as_deref(),
        Some("Contrast curve")
    );

    let flat = panels::with_scales(&set, &[0.0; mono_ui::panel::SCALES]).unwrap();
    assert!(
        flat.contrast_eq.scales.is_empty(),
        "all zero is none, as the desktop's"
    );
    assert!(panels::with_scales(&set, &[1.0; 3]).is_none());
    assert!(panels::with_scales(&set, &[f32::NAN; mono_ui::panel::SCALES]).is_none());
}

#[test]
fn a_brush_mask_takes_strokes_and_paints_where_they_go() {
    let edit = Edit::default();
    let aspect = 2.0 / 3.0;
    let brush = masks::new_mask(&edit, "Brush", aspect).unwrap();
    assert!(masks::shape(&brush).unwrap().handles().is_empty());
    let mut stroke =
        greycard_edit::brush::Stroke::new(greycard_edit::brush::Op::Add, 0.05, 0.5, 1.0);
    stroke.points.extend([[0.3, 0.3], [0.4, 0.3]]);
    let painted = masks::painted(&brush, &stroke).unwrap();
    let rasters = greycard_render::finish::rasterize(&painted.mask, aspect, |_| None);
    let at = |u: f32, v: f32| {
        painted.mask.at_with(u, v, |i, u, v| {
            rasters
                .get(i)
                .cloned()
                .flatten()
                .map_or(0.0, |r| r.0.at(u, v))
        })
    };
    assert!(
        at(0.35, 0.3) > 0.9,
        "painted under the stroke: {}",
        at(0.35, 0.3)
    );
    assert!(at(0.8, 0.1) < 0.01, "nothing far from it: {}", at(0.8, 0.1));
    let linear = masks::new_mask(&edit, "Linear", aspect).unwrap();
    assert!(
        masks::painted(&linear, &stroke).is_none(),
        "a gradient takes no stroke"
    );
}

/// The whole round on a real raw: `MONOCARD_DNG` names a monochrome DNG.
#[test]
#[ignore]
fn a_raw_opens_edits_undoes_exports_and_reopens_under_its_edit() {
    let Some(raw) = std::env::var_os("MONOCARD_DNG") else {
        return;
    };
    let raw = raw.to_string_lossy().into_owned();
    let dir = scratch("round");
    let sub = |n: &str| dir.join(n).to_string_lossy().into_owned();
    let engine = Engine::new(Dirs {
        config: sub("config"),
        cache: sub("cache"),
        data: sub("data"),
        edits: sub("edits"),
    })
    .unwrap();
    let info = engine
        .open(raw.clone(), "key".into(), "raw.dng".into())
        .unwrap();
    assert!(!info.can_undo);
    let quick = engine.quick_picture().unwrap();
    assert!(!quick.exact, "an open shows the reduced develop first");
    assert_eq!(quick.width.max(quick.height), PREVIEW);
    let first = engine.picture().unwrap();
    assert!(first.exact);
    assert!(engine.quick_picture().unwrap().exact, "then the kept one");
    assert_eq!(first.width.max(first.height), PREVIEW);
    assert_eq!(first.rgba.len(), (first.width * first.height * 4) as usize);

    let moving = engine
        .preview(Controls {
            exposure: info.controls.exposure + 0.5,
            ..info.controls.clone()
        })
        .unwrap();
    assert_ne!(moving.rgba, first.rgba);
    assert!(
        !engine.info().unwrap().can_undo,
        "a preview records nothing"
    );
    let brighter = engine
        .set(Controls {
            exposure: info.controls.exposure + 1.0,
            ..info.controls.clone()
        })
        .unwrap();
    assert_ne!(brighter.rgba, first.rgba);
    assert!(engine.info().unwrap().can_undo);
    let back = engine.undo().unwrap().expect("a step to undo");
    assert_eq!(back.rgba, first.rgba);
    engine.redo().unwrap().expect("a step to redo");

    let local = Value::Number { value: 0.5 };
    let reduced = engine
        .preview_value("local.amount".into(), local.clone())
        .unwrap();
    assert!(
        !reduced.exact,
        "a move that changes the develop shows the reduced one"
    );
    assert_eq!(reduced.width.max(reduced.height), PREVIEW);
    let recorded = engine.set_value("local.amount".into(), local).unwrap();
    assert!(
        !recorded.exact,
        "a step that changes the develop shows it reduced"
    );
    let full = engine.full_picture().unwrap().expect("the full develop");
    assert!(full.exact);
    let undone = engine.undo().unwrap().expect("the local contrast to undo");
    assert!(
        !undone.exact,
        "the develop before it is not the kept one now"
    );
    engine.full_picture().unwrap().expect("the full develop");
    engine.redo().unwrap().expect("and to redo");

    // A full develop waited on goes on and serves an edit moved on by
    // the finish alone (an exposure), and is let go for one whose develop
    // differs (the local contrast): its wait ends with none, and the
    // newer edit's is the one that lands.
    let wait_after = |then: &dyn Fn()| {
        let waiting = {
            let engine = engine.clone();
            std::thread::spawn(move || engine.full_picture().unwrap())
        };
        std::thread::sleep(std::time::Duration::from_millis(100));
        then();
        waiting.join().unwrap()
    };
    engine
        .set_value(
            "denoise.mode".into(),
            Value::Choice {
                name: "Wavelet".into(),
            },
        )
        .unwrap();
    let served = wait_after(&|| {
        engine
            .set_value("basic.exposure".into(), Value::Number { value: 0.3 })
            .unwrap();
    });
    assert!(served.is_some_and(|p| p.exact), "the same develop serves");
    engine
        .set_value("local.amount".into(), Value::Number { value: 0.2 })
        .unwrap();
    let passed = wait_after(&|| {
        engine
            .set_value("local.amount".into(), Value::Number { value: 0.7 })
            .unwrap();
    });
    assert!(passed.is_none(), "passed by an edit of other steps");
    let landed = engine.full_picture().unwrap().expect("the newer edit's");
    assert!(landed.exact);

    let s = vec![
        CurvePoint { x: 0.0, y: 0.0 },
        CurvePoint { x: 0.25, y: 0.17 },
        CurvePoint { x: 0.75, y: 0.83 },
        CurvePoint { x: 1.0, y: 1.0 },
    ];
    let shaped = engine.preview_curve(s.clone()).unwrap();
    assert!(
        shaped.exact,
        "the curve is the finish's, from the kept develop"
    );
    engine.set_curve(s.clone()).unwrap();
    let rows = engine.rows("mono-basic".into()).unwrap();
    assert_eq!(rows.iter().find(|r| r.kind == "curve").unwrap().points, s);

    // The contrast equalizer's curve by scale (§5018): a coarse scale
    // pushed changes the picture, and is the row's after.
    let before = engine.picture().unwrap();
    let mut values = vec![0.0; mono_ui::panel::SCALES];
    values[4] = 80.0;
    engine.set_scales(values.clone()).unwrap();
    let after = engine.picture().unwrap();
    assert!(after.exact);
    assert_ne!(before.rgba, after.rgba, "the curve by scale shows");
    let rows = engine.rows("mono-detail".into()).unwrap();
    assert_eq!(
        rows.iter().find(|r| r.kind == "scales").unwrap().values,
        values
    );

    let near = engine.set_loupe(Some(Point { x: 0.5, y: 0.5 })).unwrap();
    assert!(near.loupe);
    // The region denoised under the whole frame's noise, as its full
    // develop measured it, not its own (§5029).
    engine
        .with(|s| {
            let measured = s.kept.lock().unwrap().mono_noise();
            assert!(measured.is_some(), "the full develop kept its noise");
            let (_, input, _) = s.loupe_input.as_ref().expect("the loupe's input");
            let Input::Raw(frame) = input else {
                panic!("a raw's region")
            };
            assert_eq!(frame.dng.whole_noise, measured);
            Ok(())
        })
        .unwrap();
    assert_eq!(
        (near.width, near.height),
        (loupe::SIDE as u32, loupe::SIDE as u32)
    );
    let denoise = Value::Choice {
        name: "Profiled".into(),
    };
    let moved = engine.set_value("denoise.mode".into(), denoise).unwrap();
    assert!(
        moved.loupe,
        "a step under the loupe develops the region alone"
    );
    let back = engine.set_loupe(None).unwrap();
    assert!(
        !back.loupe && !back.exact,
        "back from the loupe, reduced first"
    );
    let whole = engine.picture().unwrap();
    assert!(!whole.loupe && whole.exact);

    // A linear gradient over the top, a stop darker: the picture darkens.
    let plain = engine.picture().unwrap();
    let index = engine.add_mask("Linear".into()).unwrap();
    assert_eq!(engine.masks().unwrap().len(), 1);
    engine
        .set_mask_value(
            index,
            "mask.exposure".into(),
            Value::Number { value: -1.0 },
            true,
        )
        .unwrap();
    let masked = engine.picture().unwrap();
    let mean =
        |p: &Picture| p.rgba.iter().map(|&b| b as u64).sum::<u64>() as f64 / p.rgba.len() as f64;
    assert!(
        mean(&masked) < mean(&plain) - 0.5,
        "{} against {}",
        mean(&masked),
        mean(&plain)
    );
    assert!(
        engine
            .mask_rows(index)
            .unwrap()
            .iter()
            .any(|r| r.id == "mask.exposure" && r.value == -1.0)
    );
    engine.delete_mask(index).unwrap();
    assert!(engine.masks().unwrap().is_empty());
    engine.undo().unwrap().expect("the mask back");
    assert_eq!(engine.masks().unwrap().len(), 1);

    // A develop asked for, then a mask moved and recorded while it runs,
    // as a handle dragged on the reduced picture (§5017): the first wait
    // ends, served or passed, and the wait the release asks lands the
    // full develop.
    let mode = |name: &str| Value::Choice { name: name.into() };
    let reduced = engine
        .set_value("denoise.mode".into(), mode("Wavelet"))
        .unwrap();
    assert!(!reduced.exact);
    let first = {
        let engine = engine.clone();
        std::thread::spawn(move || engine.full_picture().unwrap())
    };
    std::thread::sleep(std::time::Duration::from_millis(100));
    for value in [-0.5, -0.4, -0.3] {
        let moving = engine
            .set_mask_value(
                index,
                "mask.exposure".into(),
                Value::Number { value },
                false,
            )
            .unwrap();
        assert!(!moving.exact, "the reduced picture while the develop runs");
    }
    let released = engine
        .set_mask_value(
            index,
            "mask.exposure".into(),
            Value::Number { value: -0.3 },
            true,
        )
        .unwrap();
    let second = {
        let engine = engine.clone();
        std::thread::spawn(move || engine.full_picture().unwrap())
    };
    let first = first.join().unwrap();
    let second = second.join().unwrap();
    assert!(
        released.exact || second.as_ref().is_some_and(|p| p.exact),
        "the release's wait lands: first {:?}, second {:?}",
        first.map(|p| p.exact),
        second.map(|p| p.exact)
    );
    assert!(engine.quick_picture().unwrap().exact, "and serves the edit");

    let out = dir.join("out.jpg");
    let exported = engine.export(out.to_string_lossy().into_owned()).unwrap();
    assert!(out.exists());
    assert!(exported.width > PREVIEW);

    engine.close_frame();
    assert_eq!(gallery::is_monochrome(raw.clone()), Some(true));
    let thumb = gallery::thumbnail(raw.clone(), 256).unwrap();
    // Box downscaled by a whole factor: about the size asked, not over.
    assert!((128..=256).contains(&thumb.width.max(thumb.height)));
    assert!(engine.has_edit("key".into()));
    let again = engine.open(raw, "key".into(), "raw.dng".into()).unwrap();
    // The last exposure recorded, the one the overtaking edit set.
    assert_eq!(again.controls.exposure, 0.3);
    remove_dir_retry(&dir);
}

/// The reduced develop's draw places the masks where the full one's does
/// (§5017): on every raw `MONOCARD_DNGS` names (`:`-separated), else
/// `MONOCARD_DNG`, under a few geometries and zooms, a grid of points in
/// the masks' units lands on the view within two of the full frame's
/// pixels of where the full develop's map puts it.
#[test]
#[ignore]
fn the_reduced_develops_view_places_the_masks_as_the_full_ones() {
    let raws: Vec<String> = match std::env::var("MONOCARD_DNGS") {
        Ok(list) => list.split(':').map(String::from).collect(),
        Err(_) => match std::env::var("MONOCARD_DNG") {
            Ok(one) => vec![one],
            Err(_) => return,
        },
    };
    use greycard_edit::geometry::{Crop, Geometry};
    let geometries = [
        Geometry::default(),
        Geometry {
            angle: 7.0,
            ..Geometry::default()
        },
        Geometry {
            turns: 1,
            angle: -3.0,
            crop: Some(Crop {
                x: 0.1,
                y: 0.2,
                w: 0.6,
                h: 0.5,
            }),
            ..Geometry::default()
        },
    ];
    let view = (1080.0, 1392.0);
    for raw in raws {
        let dir = scratch("reduced-map");
        let sub = |n: &str| dir.join(n).to_string_lossy().into_owned();
        let engine = Engine::new(Dirs {
            config: sub("config"),
            cache: sub("cache"),
            data: sub("data"),
            edits: sub("edits"),
        })
        .unwrap();
        engine
            .open(raw.clone(), "key".into(), "raw.dng".into())
            .unwrap();
        let (full, reduced) = engine
            .with(|s| {
                let edit = s.edit().clone();
                let made = s.developed(&edit)?;
                let m = made.mono.as_ref().expect("a mono develop");
                let full = ((m.base.width as f32, m.base.height as f32), made.camera);
                let r = s.reduced(&edit)?;
                let m = r.mono.as_ref().expect("a mono reduced develop");
                let reduced = ((m.base.width as f32, m.base.height as f32), r.camera);
                Ok((full, reduced))
            })
            .unwrap();
        let aspect = full.0.1 / full.0.0;
        for g in &geometries {
            for (zoom, center) in [(1.0, None), (3.0, Some((0.3, 0.6)))] {
                let (a, ..) =
                    view::Map::of(full.0, g, full.1, view, zoom, center, &Default::default());
                let (b, ..) = view::Map::of(
                    reduced.0,
                    g,
                    reduced.1,
                    view,
                    zoom,
                    center,
                    &Default::default(),
                );
                // The view pixels one full-frame pixel takes, whichever
                // way the picture is turned.
                let (o, x) = (
                    a.to_view(0.5, 0.5 * aspect),
                    a.to_view(0.5 + 1.0 / full.0.0, 0.5 * aspect),
                );
                let scale = (x.0 - o.0).hypot(x.1 - o.1).max(1e-6);
                let mut worst = 0.0f32;
                for i in 0..=8 {
                    for j in 0..=8 {
                        let (u, v) = (
                            0.05 + 0.1125 * i as f32,
                            (0.05 + 0.1125 * j as f32) * aspect,
                        );
                        let (p, q) = (a.to_view(u, v), b.to_view(u, v));
                        let d = ((p.0 - q.0).powi(2) + (p.1 - q.1).powi(2)).sqrt();
                        worst = worst.max(d);
                        // And back: a touch on the reduced view is the
                        // point the full one shows there.
                        let back = b.to_source(p.0, p.1);
                        let e = ((back.0 - u).powi(2) + (back.1 - v).powi(2)).sqrt() * full.0.0;
                        assert!(e < 2.0, "{raw}: {g:?} zoom {zoom}: {e} px back");
                    }
                }
                let off = worst / scale;
                eprintln!(
                    "{raw}: full {:?} reduced {:?}, turns {} angle {} zoom {zoom}: worst {worst:.2} view px, {off:.2} frame px",
                    full.0, reduced.0, g.turns, g.angle
                );
                assert!(off < 2.0, "{raw}: {g:?} zoom {zoom}: {off} frame px off");
            }
        }
        drop(engine);
        greycard_core::testing::remove_dir_retry(&dir);
    }
}

/// The expand canvas is the edit's: a develop control, a look put on and
/// taken off, and a strength moved leave it as it was (§5036).
#[test]
fn the_expand_canvas_stays_in_the_edit_through_other_moves() {
    let square = mono_core::edit::Expand {
        ratio: 1.0,
        level: 0.2,
        ..Default::default()
    };
    let edit = MonoEdit {
        expand: square,
        ..Default::default()
    };
    let exposed = panels::applied(&edit, "basic.exposure", &Value::Number { value: 1.0 }).unwrap();
    assert_eq!(exposed.expand, square);
    let vignetted =
        panels::applied(&exposed, "vignette.amount", &Value::Number { value: -30.0 }).unwrap();
    assert_eq!(vignetted.expand, square);
    let known = looks::builtin();
    let look = known[0].name.clone();
    let on = Controls {
        look: Some(look.clone()),
        ..Controls::of(&vignetted, &known)
    }
    .applied(&vignetted, &known);
    assert_eq!(on.look.name, look);
    assert_eq!(on.expand, square);
    let half = Controls {
        look_strength: 0.5,
        ..Controls::of(&on, &known)
    }
    .applied(&on, &known);
    assert_eq!(half.expand, square);
    let off = Controls {
        look: None,
        ..Controls::of(&half, &known)
    }
    .applied(&half, &known);
    assert_eq!(off.expand, square);
}

/// Fitted, the GPU view leaves room for the canvas round the frame and
/// centres the two; the canvas the app paints is the frame's place grown
/// by the sides at the view's zoom (§5035, §5036).
#[test]
fn the_fitted_view_holds_the_frame_and_its_canvas() {
    let g = greycard_edit::geometry::Geometry::default();
    let view = (1000.0, 1000.0);
    let base = (400.0, 600.0);
    let left = mono_core::edit::Expand {
        left: 0.5,
        ..Default::default()
    };
    let (map, fit, size) = view::Map::of(base, &g, None, view, 1.0, None, &left);
    assert_eq!(size, base);
    // 300 pixels on the left of a 400 by 600 frame: 700 by 600, which a
    // view of 1000 takes at 1:1; on a view of 500, at 5/7.
    assert_eq!(fit, 1.0);
    let (_, small, _) = view::Map::of(base, &g, None, (500.0, 500.0), 1.0, None, &left);
    assert!((small - 5.0 / 7.0).abs() < 1e-6, "{small}");
    let [l, t, r, b] = map.frame_on_view(size);
    let pad = 300.0 * fit;
    // The canvas's left edge and the frame's right one equally far from
    // the view's sides: the two centred together.
    let outer_left = l - pad;
    assert!((outer_left - (view.0 - r)).abs() < 1e-3, "{outer_left} {r}");
    assert!((t - (view.1 - b)).abs() < 1e-3, "{t} {b}");
    assert!(outer_left >= -1e-3 && r <= view.0 + 1e-3);
    // No canvas: the frame alone, centred.
    let (bare, ..) = view::Map::of(base, &g, None, view, 1.0, None, &Default::default());
    let [l, _, r, _] = bare.frame_on_view(size);
    assert!((l - (view.0 - r)).abs() < 1e-3);
}

/// A Heal patch on a real raw (§5037): the full develop chooses its
/// source, the sidecar keeps it in the state without a step, and the kept
/// develop serves the edit with it, so nothing is developed again.
#[test]
#[ignore]
fn a_heal_patch_takes_its_source_and_the_develop_stays_kept() {
    let Some(raw) = std::env::var_os("MONOCARD_DNG") else {
        return;
    };
    let raw = raw.to_string_lossy().into_owned();
    let dir = scratch("heal");
    let sub = |n: &str| dir.join(n).to_string_lossy().into_owned();
    let engine = Engine::new(Dirs {
        config: sub("config"),
        cache: sub("cache"),
        data: sub("data"),
        edits: sub("edits"),
    })
    .unwrap();
    engine.open(raw, "key".into(), "raw.dng".into()).unwrap();
    engine
        .with(|s| {
            let patch = retouch::patch(s.edit(), "Heal", vec![[0.4, 0.3]], 0.01).unwrap();
            let edit = retouch::added(s.edit(), patch);
            s.record(edit)?;
            let steps = s.sidecar.position();
            let edit = s.edit().clone();
            assert!(edit.retouch.patches[0].source.is_none());
            s.developed(&edit)?;
            // The source taken, in place: no step more.
            assert_eq!(s.sidecar.position(), steps);
            let now = s.edit().clone();
            assert!(now.retouch.patches[0].source.is_some(), "no source taken");
            assert!(
                s.kept_for(&now),
                "the develop is not kept for the edit with its source"
            );
            // Undone, the patch goes with its source; redone, it comes back with it.
            assert!(s.sidecar.undo());
            assert!(s.edit().retouch.patches.is_empty());
            assert!(s.sidecar.redo());
            assert_eq!(
                s.edit().retouch.patches[0].source,
                now.retouch.patches[0].source
            );
            Ok(())
        })
        .unwrap();
    remove_dir_retry(&dir);
}

#[test]
fn a_cube_is_kept_as_a_look_listed_exported_and_deleted() {
    let dir = scratch("film");
    let sub = |n: &str| dir.join(n).to_string_lossy().into_owned();
    let dirs = || Dirs {
        config: sub("config"),
        cache: sub("cache"),
        data: sub("data"),
        edits: sub("edits"),
    };
    let engine = Engine::new(dirs()).unwrap();
    // A warm, contrasty LUT of two nodes an axis.
    let cube = dir.join("Warm.cube");
    let mut text = String::from("TITLE \"Warm\"\nLUT_3D_SIZE 2\n");
    for i in 0..8 {
        let [r, g, b] = [i % 2, i / 2 % 2, i / 4].map(|v| v as f32);
        let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        text.push_str(&format!(
            "{} {} {}\n",
            y.min(1.0),
            (y * 0.95).min(1.0),
            (y * 0.85).min(1.0)
        ));
    }
    std::fs::write(&cube, text).unwrap();
    let note = engine.import_lut(cube.to_string_lossy().into()).unwrap();
    assert!(note.contains("Warm"), "{note}");
    let again = engine.import_lut(cube.to_string_lossy().into()).unwrap();
    assert!(again.contains("Warm 2"), "{again}");
    let imported: Vec<String> = engine
        .film_looks()
        .into_iter()
        .filter(|l| l.imported)
        .map(|l| l.name)
        .collect();
    assert_eq!(imported, ["Warm", "Warm 2"]);
    // Kept across starts.
    drop(engine);
    let engine = Engine::new(dirs()).unwrap();
    assert_eq!(engine.film_looks().iter().filter(|l| l.imported).count(), 2);
    // Written as a 33-node cube, never over a file.
    let out = dir.join("out.cube");
    engine
        .export_cube("Warm".into(), out.to_string_lossy().into())
        .unwrap();
    let written = std::fs::read_to_string(&out).unwrap();
    assert!(written.contains("LUT_3D_SIZE 33"));
    assert_eq!(
        written
            .lines()
            .filter(|l| l.split_whitespace().count() == 3
                && l.starts_with(|c: char| c.is_ascii_digit()))
            .count(),
        33 * 33 * 33
    );
    // A built-in look stays; an imported one goes.
    let street = street(&looks::builtin());
    assert!(engine.delete_look(street).is_err());
    engine.delete_look("Warm 2".into()).unwrap();
    assert_eq!(engine.film_looks().iter().filter(|l| l.imported).count(), 1);
    remove_dir_retry(&dir);
}

#[test]
fn the_film_module_puts_a_look_on_takes_it_off_and_says_it() {
    let dir = scratch("film-transfer");
    let sub = |n: &str| dir.join(n).to_string_lossy().into_owned();
    let engine = Engine::new(Dirs {
        config: sub("config"),
        cache: sub("cache"),
        data: sub("data"),
        edits: sub("edits"),
    })
    .unwrap();
    let known = engine.known();
    let street = known.iter().find(|l| l.name == "Street").unwrap();
    let start = Edit {
        mono: Some(Box::new(mono_core::MonoEdit::default())),
        ..Edit::default()
    };
    let looked = Edit {
        mono: Some(Box::new(looks::apply(
            &mono_core::MonoEdit::default(),
            street,
            0.8,
        ))),
        ..Edit::default()
    };
    let applied = layout::applied(&looked, &start);
    let film = applied
        .iter()
        .find(|a| a.name == "film")
        .expect("film listed");
    assert_eq!(film.summary, "Street 80 %");
    // Taken off: back to the start's tools.
    let off = engine.transfer("film", &looked, &start, (1.0, 1.0), None);
    assert_eq!(off.mono.as_deref().unwrap().look.name, "");
    assert_eq!(
        off.mono.as_deref().unwrap().basic,
        start.mono.as_deref().unwrap().basic
    );
    // Pasted: the look at its strength.
    let on = engine.transfer("film", &start, &looked, (1.0, 1.0), None);
    assert_eq!(on.mono.as_deref().unwrap().look.name, "Street");
    assert_eq!(on.mono.as_deref().unwrap().look.strength, 0.8);
    remove_dir_retry(&dir);
}
