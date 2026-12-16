//! The full develop in the background, timed (§5009): a frame put under
//! the profiled denoise, its full develop asked, a move made a second
//! later and another recorded; when each answer comes, and when the
//! newer edit's full develop lands.
//!
//! `background_bench <raw> <scratch folder>`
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
    engine.picture()?;
    let t = Instant::now();
    let at = || t.elapsed().as_secs_f64();
    let denoise = Value::Choice {
        name: "Profiled".into(),
    };
    let p = engine.set_value("denoise.mode".into(), denoise)?;
    println!(
        "{:6.2} s  profiled recorded, shown {}",
        at(),
        if p.exact { "exact" } else { "reduced" }
    );
    let first = {
        let engine = engine.clone();
        std::thread::spawn(move || {
            let r = engine.full_picture();
            (Instant::now(), r.map(|p| p.is_some()))
        })
    };
    std::thread::sleep(std::time::Duration::from_secs(1));
    let p = engine.preview_value("basic.exposure".into(), Value::Number { value: 0.5 })?;
    println!(
        "{:6.2} s  exposure moved, shown in {:.2} s ({})",
        at(),
        p.seconds,
        if p.exact { "exact" } else { "reduced" }
    );
    let p = engine.set_value("basic.exposure".into(), Value::Number { value: 0.5 })?;
    println!(
        "{:6.2} s  exposure recorded, shown in {:.2} s",
        at(),
        p.seconds
    );
    let (when, landed) = first.join().expect("the first wait");
    println!(
        "{:6.2} s  the first full develop's wait ended: {}",
        when.duration_since(t).as_secs_f64(),
        if landed? { "landed" } else { "passed by" }
    );
    let p = engine
        .full_picture()?
        .expect("the newer edit's full develop");
    println!(
        "{:6.2} s  the newer edit's full develop landed (exact {})",
        at(),
        p.exact
    );
    Ok(())
}
