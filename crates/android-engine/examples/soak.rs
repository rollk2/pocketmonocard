//! The app's path over many raws on the phone, one after another through
//! one engine, as a long session would: open, the whole picture, the
//! loupe with the profiled denoise, back to the whole, and an export of
//! every `EXPORT_EVERY`th. One line a file: the times, the process's
//! resident memory after it and at its peak, and what failed or
//! panicked (§5006).
//!
//! `soak <list of raws, one a line> <scratch folder>`
//!
//! Copyright (C) 2026 rollk2. GPL-3.0-or-later.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Instant;

use android_engine::{Dirs, Engine, EngineError, Point, Value};

const EXPORT_EVERY: usize = 10;

/// The process's resident memory now and at its peak, in MB.
fn memory() -> (u64, u64) {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let field = |name: &str| {
        status
            .lines()
            .find(|l| l.starts_with(name))
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|v| v.parse::<u64>().ok())
            .map_or(0, |kb| kb / 1024)
    };
    (field("VmRSS:"), field("VmHWM:"))
}

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let list = std::fs::read_to_string(args.next().expect("a list of raws"))?;
    let scratch = std::path::PathBuf::from(args.next().expect("a scratch folder"));
    let sub = |n: &str| scratch.join(n).to_string_lossy().into_owned();
    let engine = Engine::new(Dirs {
        config: sub("config"),
        cache: sub("cache"),
        data: sub("data"),
        edits: sub("edits"),
    })?;
    println!("file\toutcome\topen_s\twhole_s\tloupe_s\tback_s\texport_s\trss_mb\tpeak_mb");
    for (i, raw) in list.lines().filter(|l| !l.is_empty()).enumerate() {
        let name = raw.rsplit('/').next().unwrap_or(raw);
        let mut times = [f64::NAN; 5];
        let run = catch_unwind(AssertUnwindSafe(|| -> Result<(), EngineError> {
            let mut timed = |k: usize, f: &mut dyn FnMut() -> Result<(), EngineError>| {
                let t = Instant::now();
                let r = f();
                times[k] = t.elapsed().as_secs_f64();
                r
            };
            timed(0, &mut || {
                engine
                    .open(raw.to_string(), format!("soak:{raw}"), name.to_string())
                    .map(drop)
            })?;
            timed(1, &mut || engine.picture().map(drop))?;
            timed(2, &mut || {
                engine.set_loupe(Some(Point { x: 0.5, y: 0.5 }))?;
                let profiled = Value::Choice {
                    name: "Profiled".into(),
                };
                engine
                    .preview_value("denoise.mode".into(), profiled)
                    .map(drop)
            })?;
            timed(3, &mut || engine.set_loupe(None).map(drop))?;
            if i % EXPORT_EVERY == 0 {
                let out = scratch.join("export.jpg").to_string_lossy().into_owned();
                timed(4, &mut || engine.export(out.clone()).map(drop))?;
            }
            Ok(())
        }));
        let outcome = match run {
            Ok(Ok(())) => "ok".to_string(),
            Ok(Err(EngineError::NotMono)) => "not mono".to_string(),
            Ok(Err(e)) => format!("error: {e}"),
            Err(_) => "PANIC".to_string(),
        };
        engine.close_frame();
        let (rss, peak) = memory();
        let t = |v: f64| {
            if v.is_nan() {
                "-".into()
            } else {
                format!("{v:.2}")
            }
        };
        println!(
            "{name}\t{outcome}\t{}\t{}\t{}\t{}\t{}\t{rss}\t{peak}",
            t(times[0]),
            t(times[1]),
            t(times[2]),
            t(times[3]),
            t(times[4])
        );
    }
    Ok(())
}
