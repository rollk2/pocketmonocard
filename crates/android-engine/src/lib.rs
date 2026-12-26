//! Pocket Monocard's engine: a monochrome raw opened, edited, and
//! exported, behind the small API the Android app calls through UniFFI
//! (§5002).
//!
//! One frame is open at a time. It is developed whole once, on the CPU,
//! as an export develops it; a change that leaves the develop's steps as
//! they were only finishes it again, at [`PREVIEW`] on the long edge.
//! The edit lives in a sidecar of its own in the app's folder, never
//! beside the raw.
//!
//! Copyright (C) 2026 rollk2. GPL-3.0-or-later.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use greycard_core::RawFrame;
use greycard_core::WorkingImage;
use greycard_core::decode::RawMetadata;
use greycard_edit::{Adjustment, Edit, Sidecar};
use greycard_engine::finish::{self, FinishInput};
use greycard_engine::mono;
use greycard_engine::stages::{Facts, Purpose, Steps, stages};
use greycard_engine::walk::{Input, Kept, NoHold, NoModels, plan, walk};
use greycard_render::export;
use mono_core::MonoEdit;
use mono_look::looks::{self, Look};
use mono_look::lut;

pub mod background;
pub mod controls;
pub mod curve;
pub mod expand;
pub mod frame;
pub mod gallery;
pub mod layout;
pub mod loupe;
pub mod masks;
pub mod panels;
pub mod retouch;
pub mod view;

pub use controls::Controls;
pub use curve::{CurvePoint, CurvePress};
pub use loupe::Point;
pub use masks::{MaskInfo, ViewPoint};
pub use panels::{PanelInfo, RowInfo, Value};

uniffi::setup_scaffolding!();

/// The long edge of the picture the app shows.
pub const PREVIEW: u32 = 2048;

/// The app's folders: the engine's settings, cache and data (looks,
/// profiles) go under the first three, the sidecars in `edits`.
#[derive(uniffi::Record, Debug, Clone)]
pub struct Dirs {
    pub config: String,
    pub cache: String,
    pub data: String,
    pub edits: String,
}

/// What the app shows of an open frame.
#[derive(uniffi::Record, Debug, Clone)]
pub struct FrameInfo {
    pub camera: String,
    pub width: u32,
    pub height: u32,
    pub controls: Controls,
    pub can_undo: bool,
    pub can_redo: bool,
}

/// A finished picture, eight-bit sRGB, four bytes a pixel (alpha 255),
/// rows top to bottom: what an Android `Bitmap` of `ARGB_8888` copies.
#[derive(uniffi::Record, Debug, Clone)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub seconds: f64,
    /// False for the reduced develop's picture, shown while a move that
    /// changes the develop is under way: no profiled denoise and no
    /// capture sharpen, and binned before the finish.
    pub exact: bool,
    /// The loupe's region at full size (§5005), not the whole frame.
    pub loupe: bool,
    /// Drawn on the app's GPU view (§5011), not in `rgba`, which is empty.
    pub on_view: bool,
    /// On the GPU view, zoomed past the fitted picture (§5012).
    pub zoomed: bool,
    /// On the GPU view, the expand canvas the app paints round the
    /// picture (§5035): the picture's left, top, right, bottom on the
    /// view, then the canvas's, in its pixels; empty for none. In `rgba`
    /// the canvas is drawn already.
    pub canvas: Vec<f32>,
    /// The canvas's grey, 0 black to 1 white, as the screen shows it.
    pub canvas_level: f32,
}

/// A look the Film module lists (§5046).
#[derive(uniffi::Record, Debug, Clone)]
pub struct FilmLook {
    pub name: String,
    pub description: String,
    /// Imported here, not built in: it can be deleted.
    pub imported: bool,
}

/// The open frame's look and its strength, 0 to 1.
#[derive(uniffi::Record, Debug, Clone)]
pub struct FilmState {
    pub look: Option<String>,
    pub strength: f32,
}

#[derive(uniffi::Record, Debug, Clone)]
pub struct LookInfo {
    pub name: String,
    pub description: String,
}

#[derive(uniffi::Record, Debug, Clone)]
pub struct ExportInfo {
    pub width: u32,
    pub height: u32,
    pub seconds: f64,
}

#[derive(Debug, thiserror::Error, uniffi::Error)]
#[uniffi(flat_error)]
pub enum EngineError {
    #[error("no frame is open")]
    NotOpen,
    #[error("not a monochrome raw")]
    NotMono,
    #[error("{0}")]
    Failed(String),
}

impl From<anyhow::Error> for EngineError {
    fn from(e: anyhow::Error) -> Self {
        EngineError::Failed(format!("{e:#}"))
    }
}

type Result<T> = std::result::Result<T, EngineError>;

fn failed(e: impl std::fmt::Debug) -> EngineError {
    EngineError::Failed(format!("{e:?}"))
}

/// The open frame.
struct Session {
    /// The source's name, for the export's metadata.
    name: String,
    /// The first picture not yet made: its reduced develop leaves the
    /// denoise out (§5047).
    first: bool,
    frame: Arc<RawFrame>,
    metadata: RawMetadata,
    facts: Facts,
    /// The frame as the walk reads it, and what its walks kept: a
    /// develop resumes after the last step its edit leaves as it was, so
    /// a move past the denoise does not denoise again (§5006).
    input: Input,
    /// Shared with the full develop's worker, which walks with it (§5009).
    kept: Arc<Mutex<Kept>>,
    /// The edit's generation: a new one at every change of the edit, so
    /// a full develop of an older one is no longer waited on (§5009).
    generation: u64,
    sidecar: Sidecar,
    sidecar_path: PathBuf,
    /// The last develop and the steps it walked.
    developed: Option<(Steps, FinishInput)>,
    /// The last reduced develop and its steps, kept as the full one is,
    /// so a move of the finish alone before the full develop lands is
    /// drawn from it rather than developed again (§5013).
    reduced: Option<(Steps, greycard_engine::reduced::Developed)>,
    /// Where the loupe is, while it is on.
    loupe: Option<Point>,
    /// The mask the app edits, drawn hatched on the GPU view (§5015).
    show_mask: Option<usize>,
    /// A mask moved and not yet recorded (a handle under a finger), whose
    /// handles the app draws until the release.
    /// Kept with the edit it was moved from: once the edit is another (an
    /// undo, a step recorded meanwhile) the move is stale and not shown.
    moving: Option<(Edit, Edit)>,
    /// A brush stroke under a finger (§5016): its mask, and the stroke.
    stroke: Option<(u32, greycard_edit::brush::Stroke)>,
    /// The edit a fresh open starts from: what a module removed goes
    /// back to, and what a module is listed against (§5039).
    start: Edit,
    /// The module open, and the edit it opened on.
    module: Option<(String, Edit)>,
    /// The FRAME tab up (§5038): the view shows the whole picture, the
    /// crop drawn over it by the app.
    framing: bool,
    /// The crop a drag of the frame started from, and its edit.
    frame_from: Option<(Edit, greycard_edit::geometry::Crop)>,
    /// The loupe's last develop: its region, its steps, and what it made.
    loupe_developed: Option<(greycard_core::raw::Rect, Steps, FinishInput)>,
    /// The loupe's region as the walk reads it, and what its walks kept.
    loupe_input: Option<(greycard_core::raw::Rect, Input, Kept)>,
}

impl Session {
    fn edit(&self) -> &Edit {
        self.sidecar.current()
    }

    /// The full develop's size, turned, which a crop's fractions are of.
    fn size(&self) -> (f32, f32) {
        let (w, h) = self.facts.full();
        (w as f32, h as f32)
    }

    fn mono(&self) -> MonoEdit {
        self.edit().mono.as_deref().cloned().unwrap_or_default()
    }

    /// The develop `edit` finishes from: the kept one where its steps are
    /// the edit's, else a new one.
    fn developed(&mut self, edit: &Edit) -> Result<&FinishInput> {
        let purpose = Purpose::Export(Box::default());
        let steps = stages(edit, &purpose, &self.facts, None);
        if self.developed.as_ref().is_none_or(|(s, _)| *s != steps) {
            self.developed = None;
            let mut kept = self.kept.lock().unwrap_or_else(|p| p.into_inner());
            let (made, sources) =
                develop_held(&self.input, edit, &mut kept, &NoHold).map_err(EngineError::Failed)?;
            drop(kept);
            // The sources the develop chose kept in the edit, and the
            // develop kept under the edit with them, which it is (§5037).
            self.take_sources(&sources)?;
            let mut with = edit.clone();
            with.retouch.take_sources(&sources);
            self.developed = Some((stages(&with, &purpose, &self.facts, None), made));
        }
        Ok(&self.developed.as_ref().expect("developed").1)
    }

    /// The current edit's picture: the loupe's while it is on, else the
    /// whole frame's.
    fn picture(&mut self) -> Result<Picture> {
        let edit = self.edit().clone();
        self.shown(&edit)
    }

    /// The current edit's picture without waiting on a full develop:
    /// the exact one where the kept develop serves it or the loupe is
    /// on, else the reduced develop's (§5007).
    fn quick(&mut self) -> Result<Picture> {
        let edit = self.edit().clone();
        self.quick_of(&edit)
    }

    /// [`Self::quick`] of `edit` rather than the current edit.
    fn quick_of(&mut self, edit: &Edit) -> Result<Picture> {
        let edit = edit.clone();
        if self.loupe.is_some() || self.kept_for(&edit) {
            self.shown(&edit)
        } else {
            self.reduced_picture(&edit)
        }
    }

    fn shown(&mut self, edit: &Edit) -> Result<Picture> {
        match self.loupe {
            Some(at) => self.loupe_picture(edit, at),
            None => self.picture_of(edit),
        }
    }

    /// `edit` on the loupe's region at `at`, at full size: developed
    /// alone, and again only where its steps or its region change.
    fn loupe_picture(&mut self, edit: &Edit, at: Point) -> Result<Picture> {
        let started = Instant::now();
        let region = loupe::region(&self.frame, at);
        // The whole frame's noise, as its full develop measured it: the
        // region denoised under it, as the whole is (§5029). Before a
        // full develop, the region measures its own.
        let noise = self
            .kept
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .mono_noise();
        let made_under = |input: &Input| match input {
            Input::Raw(f) => f.dng.whole_noise,
            _ => None,
        };
        if self
            .loupe_input
            .as_ref()
            .is_none_or(|(r, i, _)| *r != region || made_under(i) != noise)
        {
            let mut frame = loupe::narrowed(&self.frame, region);
            frame.dng.whole_noise = noise;
            self.loupe_input = Some((region, Input::Raw(Arc::new(frame)), Kept::new()));
            self.loupe_developed = None;
        }
        let (_, input, loupe_kept) = self.loupe_input.as_mut().expect("the loupe's input");
        let purpose = Purpose::Export(Box::default());
        let steps = stages(edit, &purpose, &input.facts(0), None);
        let kept = self
            .loupe_developed
            .as_ref()
            .is_some_and(|(r, s, _)| *r == region && *s == steps);
        if !kept {
            self.loupe_developed = None;
            let made = develop_kept(input, edit, loupe_kept)?;
            self.loupe_developed = Some((region, steps, made));
        }
        let made = &self.loupe_developed.as_ref().expect("developed").2;
        let rendered = finish::render(
            &WorkingImage::new(0, 0),
            edit,
            made,
            &mono::preview_settings(None),
        )
        .map_err(failed)?;
        let rgb = mono::preview(rendered)?;
        let (width, height, rgb) = loupe::cut(rgb.as_raw(), rgb.width(), rgb.height());
        Ok(Picture {
            width,
            height,
            rgba: rgba(&rgb),
            seconds: started.elapsed().as_secs_f64(),
            exact: true,
            loupe: true,
            on_view: false,
            zoomed: false,
            canvas: Vec::new(),
            canvas_level: 0.0,
        })
    }

    /// The edit with control `id` of the develop's panels at `value`.
    fn with_value(&self, id: &str, value: &Value) -> Result<Edit> {
        if frame::owns(id) {
            let (w, h) = self.facts.full();
            return frame::applied(
                self.edit(),
                id,
                value,
                (w as f32, h as f32),
                self.facts.camera(),
            )
            .ok_or_else(|| EngineError::Failed(format!("no control {id} takes {value:?}")));
        }
        let applied = if expand::owns(id) {
            expand::applied(&self.mono(), id, value)
        } else {
            panels::applied(&self.mono(), id, value)
        };
        let mono = applied
            .ok_or_else(|| EngineError::Failed(format!("no control {id} takes {value:?}")))?;
        Ok(Edit {
            mono: Some(Box::new(mono)),
            ..self.edit().clone()
        })
    }

    /// The edit with its tone curve through `points`.
    fn with_scales(&self, values: &[f32]) -> Result<Edit> {
        let mono = panels::with_scales(&self.mono(), values).ok_or_else(|| {
            EngineError::Failed(format!("not a value for each of {} scales", values.len()))
        })?;
        Ok(Edit {
            mono: Some(Box::new(mono)),
            ..self.edit().clone()
        })
    }

    fn with_curve(&self, points: &[CurvePoint]) -> Result<Edit> {
        let mono = panels::with_curve(&self.mono(), points)
            .ok_or_else(|| EngineError::Failed("not a curve: fewer than two inputs".into()))?;
        Ok(Edit {
            mono: Some(Box::new(mono)),
            ..self.edit().clone()
        })
    }

    /// The developed picture's height over its width: the masks' units
    /// run 0 to 1 across and 0 to this down (§5015).
    fn aspect(&self) -> f32 {
        let plane = self
            .developed
            .as_ref()
            .and_then(|(_, d)| d.mono.as_ref())
            .or_else(|| self.reduced.as_ref().and_then(|(_, r)| r.mono.as_ref()));
        if let Some(m) = plane {
            return m.base.height as f32 / m.base.width as f32;
        }
        let area = loupe::area(&self.frame);
        let (w, h) = (area.width as f32, area.height as f32);
        let turned = matches!(
            self.frame.orientation,
            greycard_core::raw::Orientation::Rotate90
                | greycard_core::raw::Orientation::Rotate270
                | greycard_core::raw::Orientation::Transpose
                | greycard_core::raw::Orientation::Transverse
        );
        if turned { w / h } else { h / w }
    }

    /// The edit with mask `index` as `f` leaves it.
    fn with_mask(
        &self,
        index: u32,
        f: impl FnOnce(&Adjustment) -> Option<Adjustment>,
    ) -> Result<Edit> {
        let mut edit = self.edit().clone();
        let a = edit
            .adjustments
            .get_mut(index as usize)
            .ok_or_else(|| EngineError::Failed(format!("no mask {index}")))?;
        *a = f(a).ok_or_else(|| EngineError::Failed(format!("mask {index} does not take that")))?;
        Ok(edit)
    }

    /// The steps the current edit's full develop walks.
    fn steps_now(&self) -> Steps {
        let purpose = Purpose::Export(Box::default());
        stages(self.edit(), &purpose, &self.facts, None)
    }

    /// Whether `edit` finishes from the kept develop.
    fn kept_for(&self, edit: &Edit) -> bool {
        let purpose = Purpose::Export(Box::default());
        self.developed
            .as_ref()
            .is_some_and(|(s, _)| *s == stages(edit, &purpose, &self.facts, None))
    }

    /// The steps of `edit`'s reduced develop.
    fn reduced_steps(&self, edit: &Edit) -> Steps {
        self.reduced_as(|| stages(edit, &Purpose::Reduced, &self.facts, None))
    }

    /// `f` as the reduced develop is walked now: with the profiled
    /// denoise once the first picture is out (§5047), so a move shows
    /// it; without it for the first, which comes sooner.
    fn reduced_as<T>(&self, f: impl FnOnce() -> T) -> T {
        if self.first {
            f()
        } else {
            greycard_engine::mono::reduced_denoised(f)
        }
    }

    /// The reduced develop `edit` finishes from: the kept one where its
    /// steps are the edit's, else a new one, kept (§5013).
    fn reduced(&mut self, edit: &Edit) -> Result<&greycard_engine::reduced::Developed> {
        let steps = self.reduced_steps(edit);
        if self.reduced.as_ref().is_none_or(|(s, _)| *s != steps) {
            self.reduced = None;
            // From the frame held open, not the file read again: the
            // decode was 0.6 to 0.8 s of each reduced develop (§5047).
            let input = self.input.clone();
            let developed = self
                .reduced_as(|| greycard_engine::reduced::develop_input(input, edit, 0, None))
                .map_err(failed)?;
            if developed.mono.is_none() {
                return Err(EngineError::NotMono);
            }
            self.reduced = Some((steps, developed));
        }
        Ok(&self.reduced.as_ref().expect("reduced").1)
    }

    /// `edit`'s picture from the reduced develop, the edit's thumbnail
    /// at [`PREVIEW`] as the editor makes it: what a move shows while
    /// the full develop it asks for would take seconds. The reduced
    /// develop is kept, so a move of the finish alone only finishes it.
    fn reduced_picture(&mut self, edit: &Edit) -> Result<Picture> {
        let started = Instant::now();
        let developed = self.reduced(edit)?;
        let plane = developed.mono.as_ref().ok_or(EngineError::NotMono)?;
        let finish = greycard_engine::edited_pictures::Finish {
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
        let made = greycard_engine::edited_pictures::make_mono(plane, &finish).map_err(failed)?;
        let big = made.big;
        let (width, height, rgba) = expanded(edit, big.width, big.height, rgba(&big.rgb));
        Ok(Picture {
            width,
            height,
            rgba,
            seconds: started.elapsed().as_secs_f64(),
            exact: false,
            loupe: false,
            on_view: false,
            zoomed: false,
            canvas: Vec::new(),
            canvas_level: 0.0,
        })
    }

    /// The edit under `controls`, the current one where they change
    /// nothing.
    fn under(&self, controls: &Controls, looks: &[Look]) -> Option<Edit> {
        let mono = controls.applied(&self.mono(), looks);
        (mono != self.mono()).then(|| Edit {
            mono: Some(Box::new(mono)),
            ..self.edit().clone()
        })
    }

    fn picture_of(&mut self, edit: &Edit) -> Result<Picture> {
        let started = Instant::now();
        let made = self.developed(edit)?;
        let settings = mono::preview_settings(Some(PREVIEW));
        let rendered =
            finish::render(&WorkingImage::new(0, 0), edit, made, &settings).map_err(failed)?;
        let rgb = mono::preview(rendered)?;
        let (width, height) = rgb.dimensions();
        let (width, height, rgba) = expanded(edit, width, height, rgba(rgb.as_raw()));
        Ok(Picture {
            width,
            height,
            rgba,
            seconds: started.elapsed().as_secs_f64(),
            exact: true,
            loupe: false,
            on_view: false,
            zoomed: false,
            canvas: Vec::new(),
            canvas_level: 0.0,
        })
    }

    /// The sources a develop chose for repair patches put in every state
    /// that has the patch, never as a step (as the desktop's
    /// `take_sources`, §724), and the sidecar saved.
    fn take_sources(&mut self, sources: &[greycard_edit::retouch::Patch]) -> Result<()> {
        if !sources.is_empty() && self.sidecar.take_sources(sources) {
            self.save()?;
        }
        Ok(())
    }

    /// Record `edit` as a step, under the words for what moved.
    fn record(&mut self, edit: Edit) -> Result<()> {
        let before = self.mono();
        let after = edit.mono.as_deref().cloned().unwrap_or_default();
        let label = panels::describe(&before, &after)
            .or_else(|| expand::describe(&before, &after))
            .or_else(|| frame::describe(self.edit(), &edit));
        if self.sidecar.record_as(edit, label) {
            self.save()?;
        }
        Ok(())
    }

    fn info(&self, looks: &[Look]) -> FrameInfo {
        let (width, height) = (self.frame.width as u32, self.frame.height as u32);
        FrameInfo {
            camera: mono_decode::camera(&self.frame),
            width,
            height,
            controls: Controls::of(&self.mono(), looks),
            can_undo: self.sidecar.position() > 0,
            can_redo: self.sidecar.position() + 1 < self.sidecar.states(),
        }
    }

    fn save(&self) -> Result<()> {
        self.sidecar.write_to(&self.sidecar_path).map_err(failed)
    }
}

/// `edit`'s develop of `input` up to the finish, as `mono::develop` makes
/// it but resuming from what `kept` holds of earlier walks of the same
/// input, and keeping this one's points there.
fn develop_kept(input: &Input, edit: &Edit, kept: &mut Kept) -> Result<FinishInput> {
    develop_held(input, edit, kept, &NoHold)
        .map(|(made, _)| made)
        .map_err(EngineError::Failed)
}

/// [`develop_kept`] under `hold`, which may stop the walk before a stage.
pub(crate) fn develop_held(
    input: &Input,
    edit: &Edit,
    kept: &mut Kept,
    hold: &dyn greycard_engine::walk::Hold,
) -> std::result::Result<(FinishInput, Vec<greycard_edit::retouch::Patch>), String> {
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
        hold,
    )
    .map_err(|e| format!("{e:?}"))?;
    let made = FinishInput {
        camera: facts.camera(),
        ..walked.finish_input()
    };
    Ok((made, walked.sources))
}

/// Eight-bit RGB as RGBA, alpha 255.
/// The app's picture of `edit` with its expand canvas (§5035).
fn expanded(edit: &Edit, width: u32, height: u32, rgba: Vec<u8>) -> (u32, u32, Vec<u8>) {
    match edit.mono.as_deref() {
        Some(m) => expand::rgba(width, height, rgba, &m.expand),
        None => (width, height, rgba),
    }
}

fn rgba(rgb: &[u8]) -> Vec<u8> {
    rgb.as_chunks::<3>()
        .0
        .iter()
        .flat_map(|[r, g, b]| [*r, *g, *b, 255])
        .collect()
}

/// The engine the app holds: one frame open at a time.
#[derive(uniffi::Object)]
pub struct Engine {
    edits: PathBuf,
    /// The built-in looks and those imported (§5046).
    looks: std::sync::RwLock<Vec<Look>>,
    /// Where the imported looks are kept.
    looks_dir: PathBuf,
    open: Mutex<Option<Session>>,
    background: background::Background,
    /// The app's GPU view, while its surface is up (§5011).
    gpu: Mutex<Option<view::Gpu>>,
}

#[uniffi::export]
impl Engine {
    /// The engine over the app's folders. The engine's stores read
    /// `XDG_CONFIG_HOME`, `XDG_CACHE_HOME`, and `XDG_DATA_HOME` before
    /// the platform's folders, which Android has none of (§5001), so they
    /// are set here; make the engine before anything else of it runs.
    #[uniffi::constructor]
    pub fn new(dirs: Dirs) -> Result<Arc<Self>> {
        for (name, dir) in [
            ("XDG_CONFIG_HOME", &dirs.config),
            ("XDG_CACHE_HOME", &dirs.cache),
            ("XDG_DATA_HOME", &dirs.data),
        ] {
            std::fs::create_dir_all(dir).map_err(failed)?;
            // Safety: set before the engine runs a thread of its own, and
            // nothing else in the process reads these.
            unsafe { std::env::set_var(name, dir) };
        }
        std::fs::create_dir_all(&dirs.edits).map_err(failed)?;
        let looks_dir = PathBuf::from(&dirs.data).join("looks");
        let mut known = looks::builtin();
        known.extend(looks::load(&looks_dir).0);
        Ok(Arc::new(Self {
            edits: PathBuf::from(dirs.edits),
            looks: std::sync::RwLock::new(known),
            looks_dir,
            open: Mutex::new(None),
            gpu: Mutex::new(None),
            // The full develop's pool beside the app's: half the cores,
            // which on the phone are its four big ones; the little ones
            // add a second to the develop and take it from the moves
            // shown meanwhile (§5009).
            background: background::Background::new(
                std::thread::available_parallelism()
                    .map_or(4, |n| n.get() / 2)
                    .max(2),
            ),
        }))
    }

    /// The built-in looks, by name.
    pub fn looks(&self) -> Vec<LookInfo> {
        self.known()
            .iter()
            .map(|l| LookInfo {
                name: l.name.clone(),
                description: l.description.clone(),
            })
            .collect()
    }

    /// Open the raw at `path` (a file descriptor's `/proc/self/fd/N`
    /// path will do) under the edit its sidecar keeps, the sidecar named
    /// by `key` (the document's URI), and `name` the file's own name.
    pub fn open(&self, path: String, key: String, name: String) -> Result<FrameInfo> {
        let path = PathBuf::from(path);
        let (frame, metadata) =
            greycard_core::decode::decode_path_with_metadata(&path).map_err(failed)?;
        let start = Edit {
            mono: Some(mono::start(&path, &frame).ok_or(EngineError::NotMono)?),
            ..Edit::default()
        };
        let sidecar_path = sidecar_path(&self.edits, &key);
        let sidecar = if sidecar_path.exists() {
            Sidecar::read(&sidecar_path, &start).map_err(failed)?
        } else {
            Sidecar::starting_at(&start)
        };
        let frame = Arc::new(frame);
        let session = Session {
            name,
            first: true,
            facts: Input::Raw(frame.clone()).facts(0),
            input: Input::Raw(frame.clone()),
            kept: Arc::new(Mutex::new(Kept::new())),
            generation: 0,
            frame,
            metadata,
            sidecar,
            sidecar_path,
            developed: None,
            reduced: None,
            loupe: None,
            show_mask: None,
            moving: None,
            stroke: None,
            loupe_developed: None,
            loupe_input: None,
            framing: false,
            frame_from: None,
            start: start.clone(),
            module: None,
        };
        let mut session = session;
        session.generation = self.background.supersede(Some(session.steps_now()));
        let info = session.info(&self.known());
        *self.session() = Some(session);
        Ok(info)
    }

    /// The open frame's picture under its edit, without waiting on a
    /// full develop: the reduced develop's ([`Picture::exact`] false)
    /// where a full one is wanted, which [`Self::picture`] then makes.
    /// What the app shows first at an open and back from the loupe.
    pub fn quick_picture(&self) -> Result<Picture> {
        self.with(|s| {
            let p = self.quick_on(s);
            s.first = false;
            p
        })
    }

    /// The app's GPU view on `window`, an `ANativeWindow` the app took
    /// from its `SurfaceView` (`NativeWindow.fromSurface`) and keeps
    /// until [`Self::detach_view`]; `width` by `height` pixels. What it
    /// found, for the app to say.
    pub fn attach_view(&self, window: u64, width: u32, height: u32) -> Result<String> {
        let mut gpu = self.gpu.lock().unwrap_or_else(|p| p.into_inner());
        // The device kept from the window before, where there was one
        // (§5036); a new one only where that fails.
        if let Some(g) = gpu.as_mut() {
            // Safety: the app keeps the window's reference until the detach.
            let again = unsafe {
                g.view
                    .reattach(window as *mut std::ffi::c_void, width, height)
            };
            if again.is_ok() {
                return Ok(g.view.adapter.clone());
            }
        }
        // Safety: as above.
        let view = unsafe { view::View::on(window as *mut std::ffi::c_void, width, height) }?;
        let adapter = view.adapter.clone();
        *gpu = Some(view::Gpu::new(view));
        Ok(adapter)
    }

    pub fn resize_view(&self, width: u32, height: u32) {
        if let Some(g) = self.gpu.lock().unwrap_or_else(|p| p.into_inner()).as_mut() {
            g.view.resize(width, height);
        }
    }

    /// The view's surface let go, before the app gives its window back.
    pub fn detach_view(&self) {
        if let Some(g) = self.gpu.lock().unwrap_or_else(|p| p.into_inner()).as_mut() {
            g.view.detach();
        }
    }

    /// A pinch and a drag on the GPU view (§5012): the zoom times `scale`
    /// about `(focus_x, focus_y)`, view pixels from its centre, then the
    /// picture moved by `(pan_x, pan_y)` view pixels; the frame drawn so.
    /// None where the GPU view does not show the frame.
    pub fn view_gesture(
        &self,
        scale: f32,
        focus_x: f32,
        focus_y: f32,
        pan_x: f32,
        pan_y: f32,
    ) -> Result<Option<Picture>> {
        self.with(|s| {
            let moved = self
                .gpu
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .as_mut()
                .is_some_and(|g| g.gesture(scale, (focus_x, focus_y), (pan_x, pan_y)));
            if !moved {
                return Ok(None);
            }
            let edit = s.edit().clone();
            self.on_gpu(s, &edit).transpose()
        })
    }

    /// The GPU view back to the fitted picture, and drawn so.
    pub fn fit_view(&self) -> Result<Option<Picture>> {
        self.with(|s| {
            if let Some(g) = self.gpu.lock().unwrap_or_else(|p| p.into_inner()).as_mut() {
                g.fit();
            }
            let edit = s.edit().clone();
            self.on_gpu(s, &edit).transpose()
        })
    }

    /// The open frame drawn on the GPU view, where its full develop is
    /// kept and the view is up; false otherwise, the picture being then
    /// the app's to show from [`Self::quick_picture`].
    pub fn draw_view(&self) -> Result<bool> {
        self.with(|s| {
            let edit = s.edit().clone();
            Ok(self.on_gpu(s, &edit).transpose()?.is_some())
        })
    }

    /// The open frame's picture under its edit as the full develop makes
    /// it, waiting on that develop without holding the frame (§5009): the
    /// moves meanwhile are shown as ever. None when the edit changed
    /// before it landed, the newer edit's being then the one to ask for.
    pub fn full_picture(&self) -> Result<Option<Picture>> {
        let asked = self.with(|s| {
            let edit = s.edit().clone();
            if s.loupe.is_some() || s.kept_for(&edit) {
                return self.gpu_or(s, &edit, Session::shown).map(Ok);
            }
            let steps = s.steps_now();
            self.background.ask(background::Job {
                generation: s.generation,
                input: s.input.clone(),
                steps: steps.clone(),
                edit,
                kept: s.kept.clone(),
            });
            Ok(Err((s.generation, steps)))
        })?;
        let (generation, steps) = match asked {
            Ok(picture) => return Ok(Some(picture)),
            Err(asked) => asked,
        };
        let Some(done) = self.background.wait(generation, &steps) else {
            return Ok(None);
        };
        let (made, sources) = done.made.map_err(EngineError::Failed)?;
        self.with(|s| {
            // The develop serves the edit now where its steps are the
            // edit's, whichever generation asked for it.
            if s.steps_now() != done.steps {
                return Ok(None);
            }
            s.take_sources(&sources)?;
            s.developed = Some((s.steps_now(), made));
            let edit = s.edit().clone();
            self.gpu_or(s, &edit, Session::picture_of).map(Some)
        })
    }

    /// The open frame's picture under its edit, developed here and now.
    pub fn picture(&self) -> Result<Picture> {
        self.with(|s| s.picture())
    }

    /// The open frame under `controls`, nothing recorded: for a slider
    /// on the move, which [`Self::set`] records when it is let go.
    pub fn preview(&self, controls: Controls) -> Result<Picture> {
        let looks = &self.known();
        self.with(|s| match s.under(&controls, looks) {
            Some(edit) => s.picture_of(&edit),
            None => s.picture(),
        })
    }

    /// The open frame under `controls`, recorded as a step of its edit
    /// when they change it.
    pub fn set(&self, controls: Controls) -> Result<Picture> {
        let looks = &self.known();
        self.with(|s| {
            if let Some(edit) = s.under(&controls, looks) {
                s.record(edit)?;
                s.generation = self.background.supersede(Some(s.steps_now()));
            }
            self.quick_on(s)
        })
    }

    /// The loupe on at `at` (§5005), or off for none: every picture after
    /// is the region's at full size until it is off again, and a step
    /// recorded meanwhile develops the region alone. Off, the picture is
    /// [`Self::quick_picture`]'s.
    pub fn set_loupe(&self, at: Option<Point>) -> Result<Picture> {
        self.with(|s| {
            s.loupe = at;
            if at.is_none() {
                s.loupe_developed = None;
                s.loupe_input = None;
            }
            self.quick_on(s)
        })
    }

    /// The edit's masks (§5015), their handles on the GPU view where it is
    /// up and has drawn the frame.
    pub fn masks(&self) -> Result<Vec<MaskInfo>> {
        self.with(|s| {
            let gpu = self.gpu.lock().unwrap_or_else(|p| p.into_inner());
            let map = gpu.as_ref().and_then(|g| g.map().cloned());
            let edit = match &s.moving {
                Some((from, moved)) if from == s.edit() => moved.clone(),
                _ => s.edit().clone(),
            };
            Ok(edit
                .adjustments
                .iter()
                .enumerate()
                .map(|(i, a)| MaskInfo {
                    index: i as u32,
                    name: a.name.clone(),
                    kind: masks::shape(a).map_or("", |sh| sh.name()).to_string(),
                    handles: match (&map, masks::shape(a)) {
                        (Some(m), Some(sh)) => sh
                            .handles()
                            .into_iter()
                            .map(|(u, v)| {
                                let (x, y) = m.to_view(u, v);
                                ViewPoint { x, y }
                            })
                            .collect(),
                        _ => Vec::new(),
                    },
                })
                .collect())
        })
    }

    /// A new mask of `kind` (`Linear` or `Radial`), recorded as a step; its
    /// index.
    pub fn add_mask(&self, kind: String) -> Result<u32> {
        self.with(|s| {
            if s.edit().adjustments.len() >= greycard_edit::MAX_MASKS {
                return Err(EngineError::Failed("the most masks a frame takes".into()));
            }
            let a = masks::new_mask(s.edit(), &kind, s.aspect())
                .ok_or_else(|| EngineError::Failed(format!("no mask of kind {kind}")))?;
            let label = format!("{} added", a.name);
            let mut edit = s.edit().clone();
            edit.adjustments.push(a);
            let index = edit.adjustments.len() as u32 - 1;
            if s.sidecar.record_as(edit, Some(label)) {
                s.save()?;
            }
            s.generation = self.background.supersede(Some(s.steps_now()));
            s.show_mask = Some(index as usize);
            Ok(index)
        })
    }

    /// The FRAME tab up or left (§5038): up, the view shows the whole
    /// straightened picture, the crop drawn over it by the app.
    pub fn frame_tab(&self, on: bool) -> Result<Picture> {
        self.with(|s| {
            s.framing = on;
            s.frame_from = None;
            self.quick_on(s)
        })
    }

    /// The crop and the whole picture on the GPU view while framed, in
    /// its pixels: left, top, right, bottom of the crop, then of the
    /// picture. Empty when not framed or nothing is drawn.
    pub fn frame_box(&self) -> Result<Vec<f32>> {
        self.with(|s| {
            let Some(map) = self.view_map().ok().filter(|_| s.framing) else {
                return Ok(Vec::new());
            };
            let ((w, h), camera) = map.source();
            let edit = match &s.frame_from {
                Some((from, _)) => s
                    .moving
                    .as_ref()
                    .filter(|(f, _)| f == from)
                    .map_or(s.edit(), |(_, m)| m),
                None => s.edit(),
            };
            let crop = edit.geometry.effective_crop(w, h, camera);
            let all = frame::whole(&edit.geometry, (w, h))
                .crop
                .expect("whole has a crop");
            Ok([map.crop_on_view(&crop), map.crop_on_view(&all)].concat())
        })
    }

    /// The crop's handle `handle` (clockwise from the top left, 8 the
    /// whole) dragged by `dx, dy` view pixels since the drag began:
    /// shown, or recorded as a step when `record`.
    pub fn drag_frame(&self, handle: i32, dx: f32, dy: f32, record: bool) -> Result<Picture> {
        self.with(|s| {
            let map = self.view_map()?;
            let ((w, h), camera) = map.source();
            let (from, start) = match &s.frame_from {
                Some((from, start)) if from == s.edit() => (from.clone(), *start),
                _ => {
                    let start = s.edit().geometry.effective_crop(w, h, camera);
                    (s.edit().clone(), start)
                }
            };
            let geometry = frame::dragged(
                &from.geometry,
                &start,
                handle,
                map.to_plane_fraction(dx, dy),
                (w, h),
                camera,
            )
            .ok_or_else(|| EngineError::Failed(format!("no handle {handle}")))?;
            let edit = Edit {
                geometry,
                ..from.clone()
            };
            if !record {
                s.frame_from = Some((from.clone(), start));
                let shown = self.gpu_or(s, &edit, Session::quick_of);
                s.moving = Some((from, edit));
                return shown;
            }
            s.frame_from = None;
            s.moving = None;
            self.frame_step(s, edit)
        })
    }

    /// The crop back to the whole picture, the aspect free, as a step.
    pub fn reset_frame(&self) -> Result<Picture> {
        self.with(|s| {
            let edit = Edit {
                geometry: frame::reset(&s.edit().geometry),
                ..s.edit().clone()
            };
            self.frame_step(s, edit)
        })
    }

    /// The crop stood on end, or back, about its centre, as a step.
    pub fn swap_frame(&self) -> Result<Picture> {
        self.with(|s| {
            let (w, h) = s.facts.full();
            let edit = Edit {
                geometry: frame::swapped(
                    &s.edit().geometry,
                    (w as f32, h as f32),
                    s.facts.camera(),
                ),
                ..s.edit().clone()
            };
            self.frame_step(s, edit)
        })
    }

    /// A Heal or Clone patch (§5037) along `points`, pixels of the GPU
    /// view (one for a spot), `radius` view pixels wide, recorded as a
    /// step: its source the develop's to choose.
    pub fn add_patch(
        &self,
        method: String,
        points: Vec<ViewPoint>,
        radius: f32,
    ) -> Result<Picture> {
        self.with(|s| {
            let map = self.view_map()?;
            let at = points
                .iter()
                .map(|p| {
                    let (u, v) = map.to_source(p.x, p.y);
                    [u, v]
                })
                .collect();
            let patch = retouch::patch(s.edit(), &method, at, map.length_to_source(radius))
                .ok_or_else(|| EngineError::Failed(format!("no {method} patch there")))?;
            let edit = retouch::added(s.edit(), patch.clone());
            let label = retouch::words(&patch, &edit);
            if s.sidecar.record_as(edit, Some(label)) {
                s.save()?;
            }
            s.generation = self.background.supersede(Some(s.steps_now()));
            self.quick_on(s)
        })
    }

    /// Patch `index` taken out, recorded as a step.
    pub fn delete_patch(&self, index: u32) -> Result<Picture> {
        self.with(|s| {
            let edit = retouch::removed(s.edit(), index as usize)
                .ok_or_else(|| EngineError::Failed(format!("no patch {index}")))?;
            if s.sidecar.record_as(edit, Some("Patch removed".into())) {
                s.save()?;
            }
            s.generation = self.background.supersede(Some(s.steps_now()));
            self.quick_on(s)
        })
    }

    /// The edit's Heal and Clone patches on the GPU view; none before a
    /// draw on it.
    pub fn patches(&self) -> Result<Vec<retouch::PatchInfo>> {
        self.with(|s| {
            let gpu = self.gpu.lock().unwrap_or_else(|p| p.into_inner());
            Ok(gpu
                .as_ref()
                .and_then(|g| g.map())
                .map_or(Vec::new(), |m| retouch::infos(s.edit(), m)))
        })
    }

    /// Mask `index` taken out, recorded as a step.
    pub fn delete_mask(&self, index: u32) -> Result<Picture> {
        self.with(|s| {
            let mut edit = s.edit().clone();
            if (index as usize) >= edit.adjustments.len() {
                return Err(EngineError::Failed(format!("no mask {index}")));
            }
            let a = edit.adjustments.remove(index as usize);
            if s.sidecar
                .record_as(edit, Some(format!("{} removed", a.name)))
            {
                s.save()?;
            }
            s.show_mask = None;
            s.generation = self.background.supersede(Some(s.steps_now()));
            self.quick_on(s)
        })
    }

    /// The mask the app edits, hatched on the GPU view; none for none.
    pub fn show_mask(&self, index: Option<u32>) -> Result<Picture> {
        self.with(|s| {
            s.show_mask = index.map(|i| i as usize);
            self.quick_on(s)
        })
    }

    /// Handle `handle` of mask `index`'s shape moved to `(x, y)`, pixels of
    /// the GPU view; recorded where `record`, shown alone otherwise (a
    /// finger still moving).
    pub fn drag_mask(
        &self,
        index: u32,
        handle: u32,
        x: f32,
        y: f32,
        record: bool,
    ) -> Result<Picture> {
        self.with(|s| {
            let map = self.view_map()?;
            let p = map.to_source(x, y);
            let edit = s.with_mask(index, |a| masks::dragged(a, handle as usize, p))?;
            self.mask_step(s, edit, record, |a| format!("{} moved", a.name))
        })
    }

    /// A brush stroke begun on mask `index` at `(x, y)`, pixels of the GPU
    /// view (§5016): `op` `Add`, `Subtract` or `Erase`, a brush of
    /// `radius` view pixels, `feather` and `flow` 0 to 1. Shown, not yet
    /// recorded.
    #[allow(clippy::too_many_arguments)]
    pub fn begin_stroke(
        &self,
        index: u32,
        op: String,
        radius: f32,
        feather: f32,
        flow: f32,
        x: f32,
        y: f32,
    ) -> Result<Picture> {
        self.with(|s| {
            let map = self.view_map()?;
            let op = greycard_edit::brush::Op::from_name(&op)
                .ok_or_else(|| EngineError::Failed(format!("no brush {op}")))?;
            let mut stroke = greycard_edit::brush::Stroke::new(
                op,
                map.length_to_source(radius).clamp(0.002, 0.5),
                feather.clamp(0.0, 1.0),
                flow.clamp(0.0, 1.0),
            );
            let (u, v) = map.to_source(x, y);
            stroke.points.push([u, v]);
            let edit = s.with_mask(index, |a| masks::painted(a, &stroke))?;
            s.stroke = Some((index, stroke));
            self.mask_step(s, edit, false, |a| a.name.clone())
        })
    }

    /// The stroke under the finger carried on through `points`, pixels of
    /// the GPU view, every one the finger passed since the last call.
    pub fn extend_stroke(&self, points: Vec<ViewPoint>) -> Result<Picture> {
        self.with(|s| {
            let map = self.view_map()?;
            let (index, mut stroke) = s
                .stroke
                .take()
                .ok_or_else(|| EngineError::Failed("no stroke begun".into()))?;
            for p in points {
                let (u, v) = map.to_source(p.x, p.y);
                stroke.points.push([u, v]);
            }
            let edit = s.with_mask(index, |a| masks::painted(a, &stroke))?;
            s.stroke = Some((index, stroke));
            self.mask_step(s, edit, false, |a| a.name.clone())
        })
    }

    /// The stroke under the finger recorded as a step, the finger lifted.
    pub fn end_stroke(&self) -> Result<Picture> {
        self.with(|s| {
            let (index, stroke) = s
                .stroke
                .take()
                .ok_or_else(|| EngineError::Failed("no stroke begun".into()))?;
            let edit = s.with_mask(index, |a| masks::painted(a, &stroke))?;
            self.mask_step(s, edit, true, |a| format!("{}: painted", a.name))
        })
    }

    /// Mask `index`'s adjustment controls.
    pub fn mask_rows(&self, index: u32) -> Result<Vec<RowInfo>> {
        self.with(|s| {
            let a = s
                .edit()
                .adjustments
                .get(index as usize)
                .ok_or_else(|| EngineError::Failed(format!("no mask {index}")))?;
            Ok(masks::rows(&a.mono.as_deref().cloned().unwrap_or_default()))
        })
    }

    /// Control `id` of mask `index` at `value`; recorded where `record`.
    pub fn set_mask_value(
        &self,
        index: u32,
        id: String,
        value: Value,
        record: bool,
    ) -> Result<Picture> {
        self.with(|s| {
            let before = s.edit().adjustments.get(index as usize).cloned();
            let edit = s.with_mask(index, |a| {
                let local =
                    masks::applied(&a.mono.as_deref().cloned().unwrap_or_default(), &id, &value)?;
                Some(Adjustment {
                    mono: Some(Box::new(local)),
                    ..a.clone()
                })
            })?;
            self.mask_step(s, edit, record, |a| {
                let old = before
                    .as_ref()
                    .and_then(|b| b.mono.as_deref().cloned())
                    .unwrap_or_default();
                let new = a.mono.as_deref().cloned().unwrap_or_default();
                masks::describe(a, &old, &new).unwrap_or_else(|| a.name.clone())
            })
        })
    }

    /// Mask `index`'s curve through `points`; recorded where `record`.
    pub fn set_mask_curve(
        &self,
        index: u32,
        points: Vec<CurvePoint>,
        record: bool,
    ) -> Result<Picture> {
        self.with(|s| {
            let edit = s.with_mask(index, |a| {
                let local =
                    masks::with_curve(&a.mono.as_deref().cloned().unwrap_or_default(), &points)?;
                Some(Adjustment {
                    mono: Some(Box::new(local)),
                    ..a.clone()
                })
            })?;
            self.mask_step(s, edit, record, |a| format!("{}: curve", a.name))
        })
    }

    /// The develop's panels, in pipeline order.
    /// The editor's modules, in the tiles' order (§5039).
    pub fn modules(&self) -> Vec<layout::ModuleInfo> {
        layout::modules()
    }

    /// The modules that change the open picture from its start, in the
    /// order the develop applies them, each with a line of its values.
    pub fn applied_modules(&self) -> Result<Vec<layout::AppliedInfo>> {
        self.with(|s| Ok(layout::applied(s.edit(), &s.start)))
    }

    /// Module `name` opened: what it is taken back to, compared with,
    /// and folded from into one step.
    pub fn module_begin(&self, name: String) -> Result<()> {
        self.with(|s| {
            s.module = Some((name, s.edit().clone()));
            Ok(())
        })
    }

    /// The picture without the open module's change while `on` (a press
    /// held on it), else as it is.
    pub fn module_compare(&self, on: bool) -> Result<Picture> {
        self.with(|s| {
            let edit = match (&s.module, on) {
                (Some((_, before)), true) => before.clone(),
                _ => s.edit().clone(),
            };
            self.gpu_or(s, &edit, Session::quick_of)
        })
    }

    /// The open module closed: kept as one step (its steps since it
    /// opened folded into one), or taken back to how it opened.
    pub fn module_done(&self, keep: bool) -> Result<Picture> {
        self.with(|s| {
            let Some((name, before)) = s.module.take() else {
                return self.quick_on(s);
            };
            let after = s.edit().clone();
            if after != before {
                // Back to the state the module opened on, when the
                // history still holds it.
                let mut back = 0;
                while s.edit() != &before && s.sidecar.position() > 0 && back < 64 {
                    s.sidecar.undo();
                    back += 1;
                }
                if s.edit() != &before {
                    // Gone from the history (too many steps): recorded.
                    let target = if keep { after.clone() } else { before.clone() };
                    s.sidecar
                        .record_as(target, Some(format!("{} closed", title_of(&name))));
                } else if keep {
                    let label = layout::summary(&name, &after, &before)
                        .map_or_else(|| title_of(&name), |w| format!("{}: {w}", title_of(&name)));
                    s.sidecar.record_as(after, Some(label));
                }
                s.save()?;
                s.generation = self.background.supersede(Some(s.steps_now()));
            }
            self.quick_on(s)
        })
    }

    /// The picture with modules `names` as at the start, to compare, the
    /// edit kept as it is; none named, the picture as it is.
    pub fn hide_modules(&self, names: Vec<String>) -> Result<Picture> {
        self.with(|s| {
            let size = s.size();
            let camera = s.facts.camera();
            let mut edit = s.edit().clone();
            for n in &names {
                edit = self.transfer(n, &edit, &s.start, size, camera);
            }
            self.gpu_or(s, &edit, Session::quick_of)
        })
    }

    /// Module `name` taken off the picture, back as at the start: one step.
    pub fn remove_module(&self, name: String) -> Result<Picture> {
        self.with(|s| {
            let edit = self.transfer(&name, s.edit(), &s.start, s.size(), s.facts.camera());
            if edit != *s.edit() {
                if s.sidecar
                    .record_as(edit, Some(format!("{} removed", title_of(&name))))
                {
                    s.save()?;
                }
                s.generation = self.background.supersede(Some(s.steps_now()));
            }
            self.quick_on(s)
        })
    }

    /// The looks the Film module offers (§5046): the built-in ones,
    /// then those imported.
    pub fn film_looks(&self) -> Vec<FilmLook> {
        let builtin: Vec<String> = looks::builtin().into_iter().map(|l| l.name).collect();
        self.known()
            .into_iter()
            .map(|l| FilmLook {
                imported: !builtin.contains(&l.name),
                name: l.name,
                description: l.description,
            })
            .collect()
    }

    /// The open frame's look, of those known, and its strength.
    pub fn film(&self) -> Result<FilmState> {
        let known = self.known();
        self.with(|s| {
            let c = Controls::of(&s.mono(), &known);
            Ok(FilmState {
                look: c.look,
                strength: c.look_strength,
            })
        })
    }

    /// The open frame with look `look` (none for none) at `strength`:
    /// recorded with `record`, else a preview of a slider on the move.
    pub fn set_film(&self, look: Option<String>, strength: f32, record: bool) -> Result<Picture> {
        let known = self.known();
        let controls = self.with(|s| {
            Ok(Controls {
                look,
                look_strength: strength,
                ..Controls::of(&s.mono(), &known)
            })
        })?;
        if record {
            self.set(controls)
        } else {
            self.preview(controls)
        }
    }

    /// The `.cube` or HaldCLUT at `path` kept as a look (§5046), named by
    /// its file, " 2" and on after a name taken. What the import says.
    pub fn import_lut(&self, path: String) -> Result<String> {
        let mut imported = lut::import_file(Path::new(&path)).map_err(failed)?;
        let base = imported.look.name.clone();
        let mut n = 1;
        while looks::free(&self.looks_dir, &imported.look.name).is_err() {
            n += 1;
            imported.look.name = format!("{base} {n}");
        }
        looks::save(&self.looks_dir, &imported.look).map_err(failed)?;
        self.looks
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .push(imported.look.clone());
        Ok(imported.note())
    }

    /// Imported look `name` let go: its file removed. A built-in one
    /// stays.
    pub fn delete_look(&self, name: String) -> Result<()> {
        if looks::builtin().iter().any(|l| l.name == name) {
            return Err(EngineError::Failed(format!("{name} is built in")));
        }
        looks::delete(&self.looks_dir, &name).map_err(failed)?;
        self.looks
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .retain(|l| l.name != name);
        Ok(())
    }

    /// Look `name` at full strength over a fresh edit, as a 3D `.cube`
    /// at `out` (§5046).
    pub fn export_cube(&self, name: String, out: String) -> Result<()> {
        let known = self.known();
        let look = known
            .iter()
            .find(|l| l.name == name)
            .ok_or_else(|| EngineError::Failed(format!("no look {name}")))?;
        let e = looks::apply(&mono_core::MonoEdit::default(), look, 1.0);
        std::fs::write(&out, lut::cube_3d(&e, &name)).map_err(failed)?;
        Ok(())
    }

    /// The open frame's edit, to paste on others (§5043).
    pub fn copy_edit(&self) -> Result<String> {
        self.with(|s| Ok(s.edit().to_json()))
    }

    /// Modules `names` of `edit` set on the open frame's edit, as one
    /// step, saved; nothing developed. Whether it changed anything.
    pub fn paste_edit(&self, edit: String, names: Vec<String>) -> Result<bool> {
        let source = Edit::from_json(&edit).map_err(|e| EngineError::Failed(e.to_string()))?;
        self.with(|s| {
            let edit = names.iter().fold(s.edit().clone(), |e, name| {
                self.transfer(name, &e, &source, s.size(), s.facts.camera())
            });
            if edit == *s.edit() {
                return Ok(false);
            }
            let label = names
                .iter()
                .map(|n| title_of(n))
                .collect::<Vec<_>>()
                .join(", ");
            if s.sidecar.record_as(edit, Some(format!("Pasted {label}"))) {
                s.save()?;
            }
            Ok(true)
        })
    }

    /// Panel `name`'s controls over the open frame's edit.
    pub fn rows(&self, name: String) -> Result<Vec<RowInfo>> {
        self.with(|s| Ok(layout::rows(&name, s.edit())))
    }

    /// The open frame with control `id` at `value`, nothing recorded:
    /// a slider on the move. Where the move changes the develop, the
    /// picture is the reduced develop's ([`Picture::exact`] false);
    /// [`Self::set_value`] develops it in full when the move ends.
    pub fn preview_value(&self, id: String, value: Value) -> Result<Picture> {
        self.with(|s| {
            let edit = s.with_value(&id, &value)?;
            match s.loupe {
                Some(at) => s.loupe_picture(&edit, at),
                None if s.kept_for(&edit) => self.gpu_or(s, &edit, Session::picture_of),
                None => self.gpu_or(s, &edit, Session::reduced_picture),
            }
        })
    }

    /// The open frame with its tone curve through `points`, nothing
    /// recorded: a point on the move. The curve is the finish's, so the
    /// picture comes from the kept develop.
    pub fn preview_curve(&self, points: Vec<CurvePoint>) -> Result<Picture> {
        self.with(|s| {
            let edit = s.with_curve(&points)?;
            self.gpu_or(s, &edit, Session::shown)
        })
    }

    /// The tone curve through `points`, recorded as a step.
    pub fn set_curve(&self, points: Vec<CurvePoint>) -> Result<Picture> {
        self.with(|s| {
            let edit = s.with_curve(&points)?;
            if edit != *s.edit() {
                s.record(edit)?;
                s.generation = self.background.supersede(Some(s.steps_now()));
            }
            self.quick_on(s)
        })
    }

    /// The contrast equalizer's curve by scale at `values` (§5018), shown
    /// and not recorded, as a bar under a finger.
    pub fn preview_scales(&self, values: Vec<f32>) -> Result<Picture> {
        self.with(|s| {
            let edit = s.with_scales(&values)?;
            match s.loupe {
                Some(at) => s.loupe_picture(&edit, at),
                None if s.kept_for(&edit) => self.gpu_or(s, &edit, Session::picture_of),
                None => self.gpu_or(s, &edit, Session::reduced_picture),
            }
        })
    }

    /// The contrast equalizer's curve by scale at `values`, recorded as
    /// a step.
    pub fn set_scales(&self, values: Vec<f32>) -> Result<Picture> {
        self.with(|s| {
            let edit = s.with_scales(&values)?;
            if edit != *s.edit() {
                s.record(edit)?;
                s.generation = self.background.supersede(Some(s.steps_now()));
            }
            self.quick_on(s)
        })
    }

    /// Control `id` set to `value` and recorded as a step, and the
    /// picture under it.
    pub fn set_value(&self, id: String, value: Value) -> Result<Picture> {
        self.with(|s| {
            let edit = s.with_value(&id, &value)?;
            if edit != *s.edit() {
                s.record(edit)?;
                s.generation = self.background.supersede(Some(s.steps_now()));
            }
            self.quick_on(s)
        })
    }

    /// The edit a step back, and its picture; none at the first.
    pub fn undo(&self) -> Result<Option<Picture>> {
        self.with(|s| {
            if !s.sidecar.undo() {
                return Ok(None);
            }
            s.save()?;
            s.generation = self.background.supersede(Some(s.steps_now()));
            self.quick_on(s).map(Some)
        })
    }

    pub fn redo(&self) -> Result<Option<Picture>> {
        self.with(|s| {
            if !s.sidecar.redo() {
                return Ok(None);
            }
            s.save()?;
            s.generation = self.background.supersede(Some(s.steps_now()));
            self.quick_on(s).map(Some)
        })
    }

    /// What the app shows of the open frame now.
    pub fn info(&self) -> Result<FrameInfo> {
        let looks = &self.known();
        self.with(|s| Ok(s.info(looks)))
    }

    /// The open frame at full size as a JPEG at `out`, with the raw's
    /// metadata and the edit in its XMP, as the editor's export writes it.
    pub fn export(&self, out: String) -> Result<ExportInfo> {
        self.export_with(out, None)
    }

    /// The open frame as [`Self::export`] makes it, for a share (§5041):
    /// with `borders` in place of the edit's own where given, the edit
    /// left as it is.
    pub fn export_shared(&self, out: String, borders: Option<Borders>) -> Result<ExportInfo> {
        self.export_with(out, borders.map(|b| b.expand()))
    }

    /// The ratios the borders take, by name, width over height; "None"
    /// for sides of their own.
    pub fn border_ratios(&self) -> Vec<BorderRatio> {
        expand::RATIOS
            .iter()
            .map(|(name, value)| BorderRatio {
                name: (*name).into(),
                value: *value,
            })
            .collect()
    }
}

/// Borders for a share (§5041): a ratio (0 for none) or sides, in
/// shares of the picture's long side, and the canvas's grey, 0 black to
/// 1 white, as the Borders module sets them.
#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct Borders {
    pub ratio: f32,
    pub top: f32,
    pub bottom: f32,
    pub left: f32,
    pub right: f32,
    pub level: f32,
}

impl Borders {
    fn expand(&self) -> mono_core::edit::Expand {
        mono_core::edit::Expand {
            ratio: self.ratio,
            top: self.top,
            bottom: self.bottom,
            left: self.left,
            right: self.right,
            level: self.level,
        }
        .held()
    }
}

#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct BorderRatio {
    pub name: String,
    pub value: f32,
}

impl Engine {
    fn known(&self) -> Vec<Look> {
        self.looks.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// `edit` with module `name` set as it is in `source`
    /// (`layout::transfer`); the Film module's look taken off and put on
    /// by the looks known (§5046).
    fn transfer(
        &self,
        name: &str,
        edit: &Edit,
        source: &Edit,
        size: (f32, f32),
        camera: Option<greycard_edit::geometry::Crop>,
    ) -> Edit {
        if name != "film" {
            return layout::transfer(name, edit, source, size, camera);
        }
        let (Some(m), Some(src)) = (edit.mono.as_deref(), source.mono.as_deref()) else {
            return edit.clone();
        };
        if m.look.name == src.look.name && m.look.strength == src.look.strength {
            return edit.clone();
        }
        let known = self.known();
        let bare = looks::remove(m, &known);
        let mono = match known.iter().find(|l| l.name == src.look.name) {
            Some(look) => looks::apply(&bare, look, src.look.strength),
            None => mono_core::MonoEdit {
                look: src.look.clone(),
                ..bare
            },
        };
        Edit {
            mono: Some(Box::new(mono)),
            ..edit.clone()
        }
    }

    fn export_with(
        &self,
        out: String,
        borders: Option<mono_core::edit::Expand>,
    ) -> Result<ExportInfo> {
        self.with(|s| {
            let started = Instant::now();
            let edit = s.edit().clone();
            let settings = export::Settings::default();
            let made = s.developed(&edit)?;
            let mut rendered =
                finish::finish_file(&WorkingImage::new(0, 0), &edit, made, &settings)?;
            // The expand canvas last, round the finished picture (§5035);
            // a share's borders in its place.
            let canvas = borders.or_else(|| edit.mono.as_deref().map(|m| m.expand));
            if let Some(canvas) = canvas {
                expand::rendered(&mut rendered, &canvas, settings.for_edit(&edit).space);
            }
            let origin = export::Origin {
                source_name: Some(s.name.clone()),
                edit: Some(edit.to_json()),
            };
            export::write(
                &rendered,
                &settings.for_edit(&edit),
                Path::new(&out),
                Some(&s.metadata),
                &origin,
            )?;
            Ok(ExportInfo {
                width: rendered.width,
                height: rendered.height,
                seconds: started.elapsed().as_secs_f64(),
            })
        })
    }
}

#[uniffi::export]
impl Engine {
    /// Whether the document `key` names has an edit of its own here.
    pub fn has_edit(&self, key: String) -> bool {
        sidecar_path(&self.edits, &key).exists()
    }

    /// The edit of the document `key` names let go, once the document
    /// is: its sidecar removed, and the frame let go too where it is the
    /// one open. Nothing where it has none.
    pub fn forget(&self, key: String) -> Result<()> {
        let path = sidecar_path(&self.edits, &key);
        {
            let mut open = self.session();
            if open.as_ref().is_some_and(|s| s.sidecar_path == path) {
                *open = None;
                drop(open);
                self.background.supersede(None);
            }
        }
        match std::fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(failed(e)),
            _ => Ok(()),
        }
    }

    /// Let the open frame go.
    pub fn close_frame(&self) {
        self.background.supersede(None);
        *self.session() = None;
    }
}

impl Engine {
    /// `edit` drawn on the GPU view, where the view is up, the loupe off,
    /// and the kept develop serves the edit; none otherwise.
    fn on_gpu(&self, s: &mut Session, edit: &Edit) -> Option<Result<Picture>> {
        if s.loupe.is_some() {
            return None;
        }
        let mut gpu = self.gpu.lock().unwrap_or_else(|p| p.into_inner());
        let g = gpu.as_mut().filter(|g| g.view.attached())?;
        // The full develop where it serves the edit, else the reduced
        // one, made where it is not kept (§5013).
        let exact = s.kept_for(edit);
        let show_mask = s.show_mask;
        let framing = s.framing;
        let drawn = if exact {
            let (_, made) = s.developed.as_ref()?;
            g.draw(made.mono.as_ref()?, edit, made.camera, show_mask, framing)
        } else {
            let reduced = match s.reduced(edit) {
                Ok(reduced) => reduced,
                Err(e) => return Some(Err(e)),
            };
            g.draw(
                reduced.mono.as_ref()?,
                edit,
                reduced.camera,
                show_mask,
                framing,
            )
        };
        let zoomed = g.zoomed();
        let canvas = g.canvas;
        Some(drawn.map(|(seconds, width, height)| Picture {
            width,
            height,
            rgba: Vec::new(),
            seconds,
            exact,
            loupe: false,
            on_view: true,
            zoomed,
            canvas: canvas.map_or(Vec::new(), |c| [c.picture, c.outer].concat()),
            canvas_level: canvas.map_or(0.0, |c| c.level),
        }))
    }

    /// The GPU view's map of its last draw, the full develop's or the
    /// reduced one's, which the masks are placed by (§5015, §5017).
    fn view_map(&self) -> Result<view::Map> {
        self.gpu
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .as_ref()
            .and_then(|g| g.map().cloned())
            .ok_or_else(|| EngineError::Failed("nothing drawn on the view to work on".into()))
    }

    /// `edit`, a mask changed in it: shown, or recorded under `words` of
    /// the mask changed and shown.
    fn mask_step(
        &self,
        s: &mut Session,
        edit: Edit,
        record: bool,
        words: impl FnOnce(&Adjustment) -> String,
    ) -> Result<Picture> {
        if !record {
            let shown = self.gpu_or(s, &edit, Session::quick_of);
            s.moving = Some((s.edit().clone(), edit));
            return shown;
        }
        s.moving = None;
        let changed = s
            .edit()
            .adjustments
            .iter()
            .zip(&edit.adjustments)
            .find(|(a, b)| a != b)
            .map(|(_, b)| words(b));
        if edit != *s.edit() {
            if s.sidecar.record_as(edit, changed) {
                s.save()?;
            }
            s.generation = self.background.supersede(Some(s.steps_now()));
        }
        self.quick_on(s)
    }

    /// `edit`, its frame changed, recorded and shown.
    fn frame_step(&self, s: &mut Session, edit: Edit) -> Result<Picture> {
        if edit != *s.edit() {
            let label = frame::describe(s.edit(), &edit);
            if s.sidecar.record_as(edit, label) {
                s.save()?;
            }
            s.generation = self.background.supersede(Some(s.steps_now()));
        }
        self.quick_on(s)
    }

    /// `edit` on the GPU view where it can be, else as `cpu` makes it.
    fn gpu_or(
        &self,
        s: &mut Session,
        edit: &Edit,
        cpu: impl FnOnce(&mut Session, &Edit) -> Result<Picture>,
    ) -> Result<Picture> {
        match self.on_gpu(s, edit) {
            Some(drawn) => drawn,
            None => cpu(s, edit),
        }
    }

    /// [`Session::quick`], on the GPU view where it can be.
    fn quick_on(&self, s: &mut Session) -> Result<Picture> {
        let edit = s.edit().clone();
        self.gpu_or(s, &edit, |s, _| s.quick())
    }

    /// The open frame's lock. A call that panicked under it (UniFFI hands
    /// the app the panic as an error) leaves it poisoned; the frame is
    /// let go then, so the app can open it again rather than fail every
    /// call after.
    fn session(&self) -> std::sync::MutexGuard<'_, Option<Session>> {
        self.open.lock().unwrap_or_else(|poisoned| {
            self.open.clear_poison();
            let mut open = poisoned.into_inner();
            *open = None;
            open
        })
    }

    fn with<T>(&self, f: impl FnOnce(&mut Session) -> Result<T>) -> Result<T> {
        let mut open = self.session();
        f(open.as_mut().ok_or(EngineError::NotOpen)?)
    }
}

/// The sidecar of the document `key` names, in `edits`: named by a
/// hash of the key, since a URI is no file name.
pub fn sidecar_path(edits: &Path, key: &str) -> PathBuf {
    use sha2::Digest;
    let hash = sha2::Sha256::digest(key.as_bytes());
    let name: String = hash[..16].iter().map(|b| format!("{b:02x}")).collect();
    edits.join(format!("{name}.{}", greycard_core::brand::SIDECAR_EXT))
}

#[cfg(test)]
mod tests;

/// A module's title by name, the name itself for one not known.
fn title_of(name: &str) -> String {
    layout::module(name).map_or_else(|| name.to_string(), |m| m.title.to_string())
}
