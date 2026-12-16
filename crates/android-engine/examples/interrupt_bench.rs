//! The profiled denoise given up part way (§5019): a frame put under it,
//! its full develop asked, the denoise's strength moved two seconds
//! later, which wants other steps; when the first develop's wait ends,
//! and when the newer edit's full develop lands.
//!
//! `interrupt_bench <raw> <scratch folder>`
//!
//! Copyright (C) 2026 rollk2. GPL-3.0-or-later.

use std::time::Instant;

use android_engine::{Dirs, Engine, Value};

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
    engine.open(raw, "bench".into(), "raw".into())?;
    engine.set_value("denoise.mode".into(), Value::Choice { name: "Off".into() })?;
    engine.picture()?;
    let t = Instant::now();
    let at = || t.elapsed().as_secs_f64();
    let denoise = Value::Choice {
        name: "Profiled".into(),
    };
    engine.set_value("denoise.mode".into(), denoise)?;
    println!("{:6.2} s  profiled recorded", at());
    let first = {
        let engine = engine.clone();
        std::thread::spawn(move || {
            let r = engine.full_picture();
            (Instant::now(), r.map(|p| p.is_some()))
        })
    };
    std::thread::sleep(std::time::Duration::from_secs(2));
    engine.set_value("denoise.strength".into(), Value::Number { value: 70.0 })?;
    println!("{:6.2} s  strength recorded", at());
    let asked = at();
    let second = {
        let engine = engine.clone();
        std::thread::spawn(move || {
            let r = engine.full_picture();
            (Instant::now(), r.map(|p| p.map(|p| p.exact)))
        })
    };
    let (when, landed) = first.join().expect("the first wait");
    println!(
        "{:6.2} s  the first full develop's wait ended: {}",
        when.duration_since(t).as_secs_f64(),
        if landed? { "landed" } else { "passed by" }
    );
    let (when, landed) = second.join().expect("the second wait");
    let done = when.duration_since(t).as_secs_f64();
    println!(
        "{done:6.2} s  the newer edit's full develop landed (exact {:?}), {:.2} s after it was asked",
        landed?,
        done - asked
    );
    Ok(())
}
