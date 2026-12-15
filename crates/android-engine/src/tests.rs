use super::*;
use greycard_core::testing::remove_dir_retry;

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
    let first = engine.picture().unwrap();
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

    let out = dir.join("out.jpg");
    let exported = engine.export(out.to_string_lossy().into_owned()).unwrap();
    assert!(out.exists());
    assert!(exported.width > PREVIEW);

    engine.close_frame();
    let again = engine.open(raw, "key".into(), "raw.dng".into()).unwrap();
    assert_eq!(again.controls.exposure, info.controls.exposure + 1.0);
    remove_dir_retry(&dir);
}
