//! A card put in a reader opens the import sheet with it as the source,
//! as a camera on the cable opens the camera window (§750). The folders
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
use std::path::PathBuf;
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
            for card in arrived(&mut seen, import::volumes(), dcim_of) {
                tracing::info!("import: a card is put in: {}", card.display());
                let sent = weak.upgrade_in_event_loop(move |app| {
                    if let Some(state) = STATE.with(|s| s.borrow().clone()) {
                        put_in(&mut state.borrow_mut(), &app, card);
                    }
                });
                if sent.is_err() {
                    return;
                }
            }
        }
    });
}

/// A card came in: the sheet opens on it where the window is free, as
/// the camera window does; otherwise the status line says so.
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
