//! Whether the walk's kept points spare the denoise when a later control
//! moves: the whole develop under the profiled denoise, then the local
//! contrast moved and the develop asked again, once from nothing and
//! once resuming from what the first walk kept (§5006).
//!
//! `kept_bench <raw>`
//!
//! Copyright (C) 2026 rollk2. GPL-3.0-or-later.

use std::sync::Arc;
use std::time::Instant;

use android_engine::panels::{self, Value};
use greycard_edit::Edit;
use greycard_engine::finish::FinishInput;
use greycard_engine::stages::{Purpose, stages};
use greycard_engine::walk::{Input, Kept, NoHold, NoModels, plan, walk};

fn develop(input: &Input, edit: &Edit, kept: &mut Kept) -> anyhow::Result<(FinishInput, f64)> {
    let t = Instant::now();
    let facts = input.facts(0);
    let purpose = Purpose::Export(Box::default());
    let steps = stages(edit, &purpose, &facts, None);
    let walked = walk(
        &steps,
        &plan(&steps, &purpose, false),
        input,
        kept,
        &mut NoModels,
        &mut None,
        &NoHold,
    )
    .map_err(|e| anyhow::anyhow!("{e:?}"))?;
    let made = FinishInput {
        camera: facts.camera(),
        ..walked.finish_input()
    };
    Ok((made, t.elapsed().as_secs_f64()))
}

fn main() -> anyhow::Result<()> {
    let raw = std::env::args().nth(1).expect("a raw");
    let path = std::path::Path::new(&raw);
    let frame = Arc::new(greycard_core::decode::decode_path(path)?);
    let start = greycard_engine::mono::start(path, &frame).unwrap_or_default();
    let set = |e: &mono_core::MonoEdit, id: &str, v: Value| panels::applied(e, id, &v).unwrap();
    let profiled = set(
        &start,
        "denoise.mode",
        Value::Choice {
            name: "Profiled".into(),
        },
    );
    let local = set(&profiled, "local.amount", Value::Number { value: 0.5 });
    let edit = |m: mono_core::MonoEdit| Edit {
        mono: Some(Box::new(m)),
        ..Edit::default()
    };
    let input = Input::Raw(frame);

    let mut kept = Kept::new();
    let (_, first) = develop(&input, &edit(profiled), &mut kept)?;
    println!("profiled, from nothing: {first:.2} s");
    let (resumed, again) = develop(&input, &edit(local.clone()), &mut kept)?;
    println!("local contrast moved, resuming: {again:.2} s");
    let (fresh, cold) = develop(&input, &edit(local), &mut Kept::new())?;
    println!("local contrast moved, from nothing: {cold:.2} s");
    let same =
        resumed.mono.as_ref().map(|m| &m.base.data) == fresh.mono.as_ref().map(|m| &m.base.data);
    println!("the resumed develop's plane is the fresh one's: {same}");
    Ok(())
}
