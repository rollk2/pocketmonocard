//! Whether a develop of a crop of the frame (its `crop` narrowed before
//! the develop) gives the pixels of the same region of the whole frame's
//! develop, and what it costs: the loupe's question (§5005).
//!
//! `crop_bench <raw> [denoise mode: off|profiled|wavelet] [side]`
//!
//! Copyright (C) 2026 rollk2. GPL-3.0-or-later.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use android_engine::panels::{self, Value};
use greycard_core::raw::Rect;
use greycard_core::{RawFrame, WorkingImage};
use greycard_edit::Edit;
use greycard_engine::{finish, mono};

/// The margin developed round the shown region and cut off after
/// (`CROP_MARGIN`, 64 when unset).
fn margin() -> usize {
    std::env::var("CROP_MARGIN")
        .ok()
        .and_then(|m| m.parse().ok())
        .unwrap_or(64)
}

fn render(frame: &Arc<RawFrame>, edit: &Edit) -> anyhow::Result<(image::RgbImage, f64)> {
    let t = Instant::now();
    let made = mono::develop(frame.clone(), edit, None)?;
    let rendered = finish::render(
        &WorkingImage::new(0, 0),
        edit,
        &made,
        &mono::preview_settings(None),
    )
    .map_err(|e| anyhow::anyhow!("{e:?}"))?;
    Ok((mono::preview(rendered)?, t.elapsed().as_secs_f64()))
}

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let path = PathBuf::from(args.next().expect("a raw"));
    let mode = args.next().unwrap_or_else(|| "Profiled".into());
    let side: usize = args.next().map_or(1024, |s| s.parse().expect("a side"));
    let frame = Arc::new(greycard_core::decode::decode_path(&path)?);
    let start = Edit {
        mono: mono::start(&path, &frame),
        ..Edit::default()
    };
    let mono_edit = start.mono.as_deref().cloned().unwrap_or_default();
    let name = match mode.to_lowercase().as_str() {
        "off" => "Off",
        "wavelet" => "Wavelet",
        _ => "Profiled",
    };
    let denoised = panels::applied(
        &mono_edit,
        "denoise.mode",
        &Value::Choice { name: name.into() },
    )
    .expect("a denoise mode");
    let edit = Edit {
        mono: Some(Box::new(denoised)),
        ..start
    };

    let (whole, seconds) = render(&frame, &edit)?;
    println!(
        "whole {}x{} in {seconds:.2} s ({name})",
        whole.width(),
        whole.height()
    );

    let area = frame.crop.unwrap_or(Rect {
        x: 0,
        y: 0,
        width: frame.width,
        height: frame.height,
    });
    // A region in the middle of the picture, with its margin.
    let margin = margin();
    let (rx, ry) = ((area.width - side) / 2, (area.height - side) / 2);
    let mut cropped = (*frame).clone();
    cropped.crop = Some(Rect {
        x: area.x + rx - margin,
        y: area.y + ry - margin,
        width: side + 2 * margin,
        height: side + 2 * margin,
    });
    let (part, seconds) = render(&Arc::new(cropped), &edit)?;
    println!("crop {}x{} in {seconds:.2} s", part.width(), part.height());

    let (mut worst, mut sum, mut off) = (0u8, 0u64, 0usize);
    for y in 0..side as u32 {
        for x in 0..side as u32 {
            let a = whole.get_pixel(rx as u32 + x, ry as u32 + y).0[0];
            let b = part.get_pixel(margin as u32 + x, margin as u32 + y).0[0];
            let d = a.abs_diff(b);
            worst = worst.max(d);
            sum += u64::from(d);
            off += usize::from(d > 1);
        }
    }
    let n = side * side;
    println!(
        "inside: worst {worst} levels, mean {:.3}, {:.2}% over 1 level",
        sum as f64 / n as f64,
        100.0 * off as f64 / n as f64
    );
    Ok(())
}
