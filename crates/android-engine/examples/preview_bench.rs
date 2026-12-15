//! Times the two ways to a 2048-pixel picture of an edit on one raw:
//! (a) the reduced develop and the edit's picture, as the editor makes
//! the edit's thumbnails; (b) the full develop once, then the finish at
//! 2048 for each change that leaves the develop's steps alone.
//!
//! `preview_bench <raw> [out-dir]`
//!
//! Copyright (C) 2026 rollk2. GPL-3.0-or-later.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use greycard_core::WorkingImage;
use greycard_edit::Edit;
use greycard_engine::stages::{Purpose, stages};
use greycard_engine::{edited_pictures, finish, mono, reduced};

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args_os().skip(1);
    let path = PathBuf::from(args.next().expect("a raw"));
    let out = args.next().map(PathBuf::from);

    let t = Instant::now();
    let frame = Arc::new(greycard_core::decode::decode_path(&path)?);
    println!("decode {:.2} s", t.elapsed().as_secs_f64());
    let mut edit = Edit {
        mono: mono::start(&path, &frame),
        ..Edit::default()
    };
    let moved = |e: &Edit, ev: f32| {
        let mut e = e.clone();
        if let Some(m) = e.mono.as_mut() {
            m.basic.exposure = ev;
        }
        e
    };

    // (a) the reduced develop, whole, for each change.
    for ev in [0.0, 1.0] {
        edit = moved(&edit, ev);
        let t = Instant::now();
        let developed =
            reduced::develop(&path, &edit, 0, None).map_err(|e| anyhow::anyhow!("{e:?}"))?;
        let dev = t.elapsed().as_secs_f64();
        let Some(plane) = &developed.mono else {
            anyhow::bail!("not a mono frame");
        };
        let finish = edited_pictures::Finish {
            edit: edit.clone(),
            turn: 0,
            source: (plane.base.width as u32, plane.base.height as u32),
            full: developed.full,
            rasters: Default::default(),
            clip_level: developed.clip_level,
            guide: Some(developed.guide.clone()),
            kind: developed.kind,
            white: developed.white.clone(),
            detail: developed.detail.clone(),
            camera: developed.camera,
        };
        let made =
            edited_pictures::make_mono(plane, &finish).map_err(|e| anyhow::anyhow!("{e:?}"))?;
        println!(
            "(a) ev {ev}: reduced develop {dev:.2} s, picture {:.2} s, total {:.2} s, {}x{}",
            t.elapsed().as_secs_f64() - dev,
            t.elapsed().as_secs_f64(),
            made.big.width,
            made.big.height
        );
        if let Some(dir) = &out {
            image::RgbImage::from_raw(made.big.width, made.big.height, made.big.rgb.clone())
                .expect("size")
                .save(dir.join(format!("a-ev{ev}.jpg")))?;
        }
    }

    // (b) the full develop once, the finish at 2048 for each change.
    let facts = greycard_engine::walk::Input::Raw(frame.clone()).facts(0);
    let purpose = Purpose::Export(Box::default());
    let t = Instant::now();
    edit = moved(&edit, 0.0);
    let made = mono::develop(frame.clone(), &edit, None)?;
    println!("(b) full develop {:.2} s", t.elapsed().as_secs_f64());
    let empty = WorkingImage::new(0, 0);
    for ev in [0.0, 1.0, -0.5] {
        let next = moved(&edit, ev);
        let same = stages(&next, &purpose, &facts, None) == stages(&edit, &purpose, &facts, None);
        let t = Instant::now();
        let rendered = finish::render(&empty, &next, &made, &mono::preview_settings(Some(2048)))
            .map_err(|e| anyhow::anyhow!("{e:?}"))?;
        let picture = mono::preview(rendered)?;
        println!(
            "(b) ev {ev}: same steps {same}, finish {:.2} s, {}x{}",
            t.elapsed().as_secs_f64(),
            picture.width(),
            picture.height()
        );
        if let Some(dir) = &out {
            picture.save(dir.join(format!("b-ev{ev}.jpg")))?;
        }
    }
    Ok(())
}
