//! The few controls the first app has, read from a mono edit and laid
//! over one.
//!
//! Copyright (C) 2026 rollk2. GPL-3.0-or-later.

use mono_core::MonoEdit;
use mono_look::looks::{self, Look};

/// Exposure in EV (−5 to 5), contrast (−100 to 100), as Monocard's Basic
/// panel has them, and the look by name with its strength (0 to 1).
#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct Controls {
    pub exposure: f32,
    pub contrast: f32,
    pub look: Option<String>,
    pub look_strength: f32,
}

impl Controls {
    /// The controls `edit` stands at. A look the app does not know (one
    /// the camera's mode named, say) reads as none.
    pub fn of(edit: &MonoEdit, known: &[Look]) -> Self {
        let named = known.iter().any(|l| l.name == edit.look.name);
        Self {
            exposure: edit.basic.exposure,
            contrast: edit.basic.contrast,
            look: named.then(|| edit.look.name.clone()),
            look_strength: if named { edit.look.strength } else { 1.0 },
        }
    }

    /// `edit` under these controls: the look first (taken off, put on, or
    /// its strength moved, as Monocard's look panel does), then exposure
    /// and contrast over it.
    pub fn applied(&self, edit: &MonoEdit, known: &[Look]) -> MonoEdit {
        let now = Self::of(edit, known);
        let strength = self.look_strength.clamp(0.0, 1.0);
        let mut out = if self.look != now.look {
            let bare = looks::remove(edit, known);
            match self
                .look
                .as_ref()
                .and_then(|n| known.iter().find(|l| &l.name == n))
            {
                Some(look) => looks::apply(&bare, look, strength),
                None => bare,
            }
        } else if self.look.is_some() && strength != now.look_strength {
            looks::set_strength(edit, strength, known)
        } else {
            edit.clone()
        };
        // Set over the look only when moved, so a look that names them
        // keeps its own.
        if self.exposure != now.exposure {
            out.basic.exposure = self.exposure.clamp(-5.0, 5.0);
        }
        if self.contrast != now.contrast {
            out.basic.contrast = self.contrast.clamp(-100.0, 100.0);
        }
        out
    }
}
