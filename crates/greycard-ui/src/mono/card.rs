//! A card put in a reader opens the camera window on it, with its
//! pictures, as a camera on the cable does (§751); a build without the
//! camera window opens the import sheet with it as the source (§750). The folders
//! volumes are mounted under are read every [`EVERY`] on a thread of its
//! own; a volume seen for the first time is asked once whether it holds
//! a `DCIM` folder, which a stat of a sleeping drive can make wait. A
//! card in the reader when the window opens is not offered: it is the
//! one put in after that is.
//!
//! Ceiling: a poll, so a card is noticed up to [`EVERY`] late. The
//! system's own mount notices (DiskArbitration, udisks, WM_DEVICECHANGE)
//! would be at once, at three times the code.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use slint::ComponentHandle;

use crate::{App, STATE, State, import};

const EVERY: Duration = Duration::from_secs(2);

/// The cards that came in since `before`: each volume in `now` seen for
/// the first time and holding a `DCIM` folder, that folder. `before`
/// becomes `now`, with what was found of each volume.
pub(crate) fn arrived(
    before: &mut HashMap<PathBuf, Option<PathBuf>>,
    now: Vec<PathBuf>,
    dcim: impl Fn(&PathBuf) -> Option<PathBuf>,
) -> Vec<PathBuf> {
    let now: HashSet<PathBuf> = now.into_iter().collect();
    before.retain(|v, _| now.contains(v));
    let mut came = Vec::new();
    for v in now {
        if before.contains_key(&v) {
            continue;
        }
        let found = dcim(&v);
        if let Some(d) = &found {
            came.push(d.clone());
        }
        before.insert(v, found);
    }
    came.sort();
    came
}

fn dcim_of(volume: &PathBuf) -> Option<PathBuf> {
    import::find_card(std::slice::from_ref(volume))
}

/// Start looking for cards; the thread ends with the window.
pub(crate) fn install(app: &App) {
    let weak = app.as_weak();
    std::thread::spawn(move || {
        let mut seen = HashMap::new();
        arrived(&mut seen, import::volumes(), dcim_of);
        loop {
            std::thread::sleep(EVERY);
            let now = import::volumes();
            let gone: Vec<PathBuf> = seen
                .iter()
                .filter(|(v, _)| !now.contains(v))
                .filter_map(|(_, d)| Some(d.as_ref()?.parent()?.to_path_buf()))
                .collect();
            let came = arrived(&mut seen, now, dcim_of);
            if gone.is_empty() && came.is_empty() {
                continue;
            }
            let sent = weak.upgrade_in_event_loop(move |app| {
                let Some(state) = STATE.with(|s| s.borrow().clone()) else {
                    return;
                };
                let mut st = state.borrow_mut();
                for root in gone {
                    taken_out(&mut st, &app, &root);
                }
                for card in came {
                    tracing::info!("import: a card is put in: {}", card.display());
                    put_in(&mut st, &app, card);
                }
            });
            if sent.is_err() {
                return;
            }
        }
    });
}

/// A card came in: it is the camera window's camera, which opens where
/// the window is free.
#[cfg(mono_usb)]
fn put_in(st: &mut State, app: &App, card: PathBuf) {
    if st.import.job.is_some() {
        return;
    }
    if let Some(root) = card.parent() {
        super::usb::card_in(st, app, root.to_path_buf());
    }
}

#[cfg(mono_usb)]
fn taken_out(st: &mut State, app: &App, root: &Path) {
    super::usb::card_out(st, app, root);
}

#[cfg(not(mono_usb))]
fn taken_out(_st: &mut State, _app: &App, _root: &Path) {}

/// A card came in: the sheet opens on it where the window is free, as
/// the camera window does; otherwise the status line says so.
#[cfg(not(mono_usb))]
fn put_in(st: &mut State, app: &App, card: PathBuf) {
    if st.import.job.is_some() {
        return;
    }
    if !super::popup(st, app) {
        app.set_status("A card is in the reader: Import... copies its photos".into());
        return;
    }
    st.import.source = Some(card);
    crate::panel::import::ask(st, app);
}
