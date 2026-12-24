//! The full develop off the engine's lock (§5009): one worker thread with
//! a rayon pool of its own walks the whole frame while the app's moves
//! go on being shown from the kept develop, the reduced one, or the
//! loupe. Each change of the edit is a new generation with the steps
//! its develop walks. A walk whose steps are the newest's goes on and
//! serves it (an exposure moved, say); one whose steps are not gives way
//! at its next stage, and what it made is let go but for the points it
//! kept, which the next walk resumes from.
//!
//! Copyright (C) 2026 rollk2. GPL-3.0-or-later.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex};

use greycard_edit::Edit;
use greycard_engine::finish::FinishInput;
use greycard_engine::stages::{Stage, Steps};
use greycard_engine::walk::{Hold, Input, Kept};

/// A walk asked of the worker.
pub struct Job {
    pub generation: u64,
    pub input: Input,
    pub edit: Edit,
    pub steps: Steps,
    pub kept: Arc<Mutex<Kept>>,
}

/// A walk the worker ended: its generation, its steps, and what it made,
/// or why not (it gave way, or a stage failed).
pub struct Done {
    pub generation: u64,
    pub steps: Steps,
    /// And the repair patches the walk chose sources for (§5037).
    pub made: Result<(FinishInput, Vec<greycard_edit::retouch::Patch>), String>,
}

/// The worker and what it hands back.
pub struct Background {
    jobs: Sender<Job>,
    shared: Arc<Shared>,
}

struct Shared {
    /// The generation the app wants now.
    latest: AtomicU64,
    /// The steps its develop walks; none with no frame open.
    wanted: Mutex<Option<Steps>>,
    /// The last walk ended.
    done: Mutex<Option<Done>>,
    changed: Condvar,
}

/// Gives way before a stage once a newer generation is wanted.
struct GiveWay<'a> {
    generation: u64,
    steps: &'a Steps,
    shared: &'a Shared,
}

impl GiveWay<'_> {
    /// Whether a newer edit wants other steps than this walk's.
    fn passed(&self) -> bool {
        self.shared.latest.load(Ordering::Acquire) > self.generation
            && !self.shared.serves(self.steps)
    }
}

impl Hold for GiveWay<'_> {
    fn give_way(&self, _next: &Stage) -> bool {
        self.passed()
    }

    /// Inside the profiled denoise too, between its batches of bands and
    /// its scales (§5019): the walk passed stops there, not at its end.
    fn give_way_inside(&self, _stage: &Stage) -> bool {
        self.passed()
    }
}

impl Shared {
    /// Whether a walk of `steps` makes what the newest edit wants.
    fn serves(&self, steps: &Steps) -> bool {
        self.wanted
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .as_ref()
            .is_some_and(|w| w == steps)
    }
}

impl Background {
    /// The worker, its pool `threads` wide.
    pub fn new(threads: usize) -> Self {
        let (jobs, rx) = channel();
        let shared = Arc::new(Shared {
            latest: AtomicU64::new(0),
            wanted: Mutex::new(None),
            done: Mutex::new(None),
            changed: Condvar::new(),
        });
        let worker = shared.clone();
        std::thread::Builder::new()
            .name("full develop".into())
            .spawn(move || work(rx, &worker, threads))
            .expect("the full develop's thread");
        Self { jobs, shared }
    }

    /// A new generation, whose develop walks `steps` (none with no frame
    /// open): a walk asked before goes on only where its steps are these.
    /// The generation to ask and wait under from now.
    pub fn supersede(&self, steps: Option<Steps>) -> u64 {
        *self.shared.wanted.lock().unwrap_or_else(|p| p.into_inner()) = steps;
        let generation = self.shared.latest.fetch_add(1, Ordering::AcqRel) + 1;
        // Wake the waiters, who look again and find themselves passed.
        let _guard = self.shared.done.lock().unwrap_or_else(|p| p.into_inner());
        self.shared.changed.notify_all();
        generation
    }

    pub fn ask(&self, job: Job) {
        // The worker outlives every engine; a send can only fail once
        // the process is going.
        let _ = self.jobs.send(job);
    }

    /// The walk that makes `steps`, asked at `generation` or after, once
    /// it ends; none once the newest edit wants other steps.
    pub fn wait(&self, generation: u64, steps: &Steps) -> Option<Done> {
        let mut done = self.shared.done.lock().unwrap_or_else(|p| p.into_inner());
        loop {
            if done
                .as_ref()
                .is_some_and(|d| d.generation >= generation && d.steps == *steps)
            {
                return done.take();
            }
            if self.shared.latest.load(Ordering::Acquire) > generation && !self.shared.serves(steps)
            {
                return None;
            }
            done = self
                .shared
                .changed
                .wait(done)
                .unwrap_or_else(|p| p.into_inner());
        }
    }
}

fn work(rx: Receiver<Job>, shared: &Shared, threads: usize) {
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .thread_name(|i| format!("full develop {i}"))
        .build()
        .expect("the full develop's pool");
    while let Ok(mut job) = rx.recv() {
        // Of the walks asked meanwhile, the last.
        while let Ok(newer) = rx.try_recv() {
            job = newer;
        }
        if shared.latest.load(Ordering::Acquire) > job.generation && !shared.serves(&job.steps) {
            continue;
        }
        let hold = GiveWay {
            generation: job.generation,
            steps: &job.steps,
            shared,
        };
        let made = pool.install(|| {
            let mut kept = job.kept.lock().unwrap_or_else(|p| p.into_inner());
            crate::develop_held(&job.input, &job.edit, &mut kept, &hold)
        });
        let mut done = shared.done.lock().unwrap_or_else(|p| p.into_inner());
        *done = Some(Done {
            generation: job.generation,
            steps: job.steps,
            made,
        });
        shared.changed.notify_all();
    }
}
