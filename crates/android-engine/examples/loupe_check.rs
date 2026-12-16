//! Whether the loupe shows the region of the whole picture it is put on:
//! its picture against the same square of the whole frame's develop at
//! full size, for a few points (§5005).
//!
//! `loupe_check <raw> [profiled]`: with `profiled`, under the profiled
//! denoise, the whole and the loupe alike (§5029).
//!
//! Copyright (C) 2026 rollk2. GPL-3.0-or-later.

use android_engine::{Dirs, Engine, Point, loupe};
use greycard_core::WorkingImage;
use greycard_edit::Edit;
use greycard_engine::{finish, mono};
use std::sync::Arc;

fn main() -> anyhow::Result<()> {
    let raw = std::env::args().nth(1).expect("a raw");
    let profiled = std::env::args().nth(2).as_deref() == Some("profiled");
    let dir = std::env::temp_dir().join(format!("loupe-check-{}", std::process::id()));
    let sub = |n: &str| dir.join(n).to_string_lossy().into_owned();
    let engine = Engine::new(Dirs {
        config: sub("config"),
        cache: sub("cache"),
        data: sub("data"),
        edits: sub("edits"),
    })?;
    engine.open(raw.clone(), "key".into(), "raw".into())?;

    let path = std::path::Path::new(&raw);
    let frame = Arc::new(greycard_core::decode::decode_path(path)?);
    let mut edit = Edit {
        mono: mono::start(path, &frame),
        ..Edit::default()
    };
    if profiled {
        if let Some(m) = edit.mono.as_mut() {
            m.denoise.mode = mono_core::edit::DenoiseMode::Profiled;
        }
        let mode = android_engine::Value::Choice {
            name: "Profiled".into(),
        };
        engine.set_value("denoise.mode".into(), mode)?;
    }
    // The whole frame developed first, as the app does at an open: the
    // loupe takes its noise (§5029).
    engine.picture()?;
    let made = mono::develop(frame.clone(), &edit, None)?;
    let whole = mono::preview(
        finish::render(
            &WorkingImage::new(0, 0),
            &edit,
            &made,
            &mono::preview_settings(None),
        )
        .map_err(|e| anyhow::anyhow!("{e:?}"))?,
    )?;
    println!(
        "whole {}x{}, {:?}",
        whole.width(),
        whole.height(),
        frame.orientation
    );

    for (x, y) in [(0.5, 0.5), (0.25, 0.3), (0.8, 0.7)] {
        let p = engine.set_loupe(Some(Point { x, y }))?;
        let side = loupe::SIDE as i64;
        // The square of the whole picture about the same point, held inside.
        let (w, h) = (whole.width() as i64, whole.height() as i64);
        let x0 = ((x as f64 * w as f64) as i64 - side / 2).clamp(0, w - side);
        let y0 = ((y as f64 * h as f64) as i64 - side / 2).clamp(0, h - side);
        // The best of small shifts, since the loupe's region is placed
        // on the sensor and rounded there.
        let mut best = (f64::MAX, 0, 0);
        for dy in -8..=8i64 {
            for dx in -8..=8i64 {
                let mut sum = 0u64;
                for j in (0..side).step_by(4) {
                    for i in (0..side).step_by(4) {
                        let (wx, wy) = (x0 + i + dx, y0 + j + dy);
                        if wx < 0 || wy < 0 || wx >= w || wy >= h {
                            sum += 255;
                            continue;
                        }
                        let a = whole.get_pixel(wx as u32, wy as u32).0[0];
                        let b = p.rgba[((j * p.width as i64 + i) * 4) as usize];
                        sum += u64::from(a.abs_diff(b));
                    }
                }
                let mean = sum as f64 / ((side / 4) * (side / 4)) as f64;
                if mean < best.0 {
                    best = (mean, dx, dy);
                }
            }
        }
        // At that shift, every pixel: how many part by more than a
        // level, and the most.
        let (mut over, mut most, mut n) = (0u64, 0u8, 0u64);
        for j in 0..side {
            for i in 0..side {
                let (wx, wy) = (x0 + i + best.1, y0 + j + best.2);
                if wx < 0 || wy < 0 || wx >= w || wy >= h {
                    continue;
                }
                let a = whole.get_pixel(wx as u32, wy as u32).0[0];
                let b = p.rgba[((j * p.width as i64 + i) * 4) as usize];
                let d = a.abs_diff(b);
                over += u64::from(d > 1);
                most = most.max(d);
                n += 1;
            }
        }
        println!(
            "at ({x}, {y}): {}x{}, mean difference {:.2} levels at a shift of ({}, {}); {:.1} % by more than one, the most {most}",
            p.width,
            p.height,
            best.0,
            best.1,
            best.2,
            100.0 * over as f64 / n.max(1) as f64
        );
    }
    greycard_core::testing::remove_dir_retry(&dir);
    Ok(())
}
