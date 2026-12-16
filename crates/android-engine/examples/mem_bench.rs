//! The engine's memory through a session on one raw, step by step: what
//! the process holds after each step and at its peak, now that a walk's
//! kept points stay with the open frame (§5006).
//!
//! `mem_bench <raw> <scratch folder>`
//!
//! Copyright (C) 2026 rollk2. GPL-3.0-or-later.

use std::time::Instant;

use android_engine::{Dirs, Engine, Point, Value};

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
    let raw = args.next().expect("a raw");
    let scratch = std::path::PathBuf::from(args.next().expect("a scratch folder"));
    let sub = |n: &str| scratch.join(n).to_string_lossy().into_owned();
    let engine = Engine::new(Dirs {
        config: sub("config"),
        cache: sub("cache"),
        data: sub("data"),
        edits: sub("edits"),
    })?;
    let number = |v: f32| Value::Number { value: v };
    let choice = |n: &str| Value::Choice { name: n.into() };
    let step = |what: &str, f: &mut dyn FnMut() -> anyhow::Result<()>| -> anyhow::Result<()> {
        let t = Instant::now();
        f()?;
        let (rss, peak) = memory();
        println!(
            "{what:<40} {:>6.2} s  rss {rss:>5} MB  peak {peak:>5} MB",
            t.elapsed().as_secs_f64()
        );
        Ok(())
    };
    step("open", &mut || {
        Ok(engine
            .open(raw.clone(), "mem".into(), "raw".into())
            .map(drop)?)
    })?;
    step("whole picture", &mut || Ok(engine.picture().map(drop)?))?;
    step("denoise profiled (whole)", &mut || {
        Ok(engine
            .set_value("denoise.mode".into(), choice("Profiled"))
            .map(drop)?)
    })?;
    step("local contrast 0.5 (whole, resumed)", &mut || {
        Ok(engine
            .set_value("local.amount".into(), number(0.5))
            .map(drop)?)
    })?;
    step("exposure +0.5 (finish only)", &mut || {
        Ok(engine
            .set_value("basic.exposure".into(), number(0.5))
            .map(drop)?)
    })?;
    step("loupe on", &mut || {
        Ok(engine.set_loupe(Some(Point { x: 0.5, y: 0.5 })).map(drop)?)
    })?;
    step("denoise strength 80 (loupe)", &mut || {
        Ok(engine
            .set_value("denoise.strength".into(), number(80.0))
            .map(drop)?)
    })?;
    step("loupe off (whole)", &mut || {
        Ok(engine.set_loupe(None).map(drop)?)
    })?;
    let out = scratch.join("export.jpg").to_string_lossy().into_owned();
    step("export", &mut || {
        Ok(engine.export(out.clone()).map(drop)?)
    })?;
    step("close", &mut || {
        engine.close_frame();
        Ok(())
    })?;
    step("open again, its edit under the denoise", &mut || {
        Ok(engine
            .open(raw.clone(), "mem".into(), "raw".into())
            .map(drop)?)
    })?;
    step("quick picture (reduced)", &mut || {
        Ok(engine.quick_picture().map(drop)?)
    })?;
    step("full picture", &mut || Ok(engine.picture().map(drop)?))?;
    Ok(())
}
