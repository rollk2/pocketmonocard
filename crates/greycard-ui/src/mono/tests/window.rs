//! Monocard's window against Greycard's (§753): the same `App` to the
//! Rust side, and nothing of it left bound to no element by the copy.

use std::collections::BTreeSet;

/// Greycard's root, which this build does not compile.
fn stock() -> String {
    let path = std::path::Path::new(crate::PANEL_DIR).join("../app.slint");
    std::fs::read_to_string(path).expect("greycard-slint's app.slint")
}

/// The root's own declarations: what the generated `App` has. Each is at
/// the root's indent, and its kind is "property", "callback", or
/// "function".
fn declared(text: &str) -> BTreeSet<(&'static str, String)> {
    let name = |rest: &str| -> String {
        rest.chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect()
    };
    let mut all = BTreeSet::new();
    for line in text.lines() {
        let Some(line) = line.strip_prefix("    ") else {
            continue;
        };
        if line.starts_with(' ') {
            continue;
        }
        let line = line.strip_prefix("pure ").unwrap_or(line);
        let line = line.strip_prefix("public ").unwrap_or(line);
        let line = line.strip_prefix("pure ").unwrap_or(line);
        if let Some(rest) = line.strip_prefix("callback ") {
            all.insert(("callback", name(rest)));
        } else if let Some(rest) = line.strip_prefix("function ") {
            all.insert(("function", name(rest)));
        } else if let Some(at) = line.find("property <") {
            let public = ["in ", "out ", "in-out "]
                .iter()
                .any(|v| line.starts_with(v));
            // Past the type, whose own angle brackets may nest.
            let mut depth = 0;
            let rest = &line[at + "property ".len()..];
            let end = rest.char_indices().find_map(|(i, c)| {
                match c {
                    '<' => depth += 1,
                    '>' => depth -= 1,
                    _ => {}
                }
                (depth == 0).then_some(i + 1)
            });
            if let (true, Some(end)) = (public, end) {
                all.insert(("property", name(rest[end..].trim_start())));
            }
        }
    }
    all
}

/// The declarations of `text` that nothing in it names as `root.NAME`:
/// a property no element reads or sets, a callback no element calls.
fn unbound(text: &str) -> BTreeSet<String> {
    declared(text)
        .into_iter()
        .filter(|(kind, _)| *kind != "function")
        .map(|(_, name)| name)
        .filter(|name| {
            let named = format!("root.{name}");
            !text.match_indices(&named).any(|(at, _)| {
                let next = text[at + named.len()..].chars().next();
                !next.is_some_and(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
            })
        })
        .collect()
}

/// What only Monocard's root declares: its CAMERA window's function.
const OURS: [(&str, &str); 1] = [("function", "camera-show")];

/// What Greycard's root binds and Monocard's does not, on purpose. Each is
/// still declared, so the Rust side sets and hears it as before.
const DROPPED: [&str; 194] = [
    // The cull view has no sections: its rows are the bars' and the menus'.
    "cull-order",
    // The mono panels have their own order, `Mono.sections`.
    "develop-order",
    // One channel has three scopes: the histogram, the wave, and the raw.
    "scopes",
    // The color sections' own, which Monocard's window does not build
    // (§753): the look, the white balance, the camera profile, the light,
    // the color, the curves, the mixer, black and white, the grading, the
    // tint, the noise, the detail, the sharpen, the stock vignette and
    // grain, the proof, the monitor, and the demosaic.
    "as-shot",
    "as-shot-toggled",
    "blacks",
    "bw-band",
    "bw-band-changed",
    "bw-changed",
    "bw-enabled",
    "bw-filter",
    "bw-filter-changed",
    "bw-reset",
    "bw-strength",
    "bw-weight",
    "camera-profile",
    "camera-profile-group-toggled",
    "camera-profile-has-curve",
    "camera-profile-note",
    "camera-profile-picked",
    "camera-profile-rows",
    "camera-profile-warning",
    "camera-profiles-all",
    "camera-profiles-all-changed",
    "camera-profiles-any",
    "camera-tone-curve",
    "color-enabled",
    "contrast",
    "curve-channel",
    "curve-channel-changed",
    "curve-double",
    "curve-mode",
    "curve-mode-changed",
    "curve-move",
    "curve-point-in",
    "curve-point-out",
    "curve-press",
    "curve-release",
    "curve-reset",
    "curve-selected",
    "curve-typed",
    "curves-enabled",
    "demosaic",
    "demosaic-hint",
    "demosaic-picked",
    "demosaics",
    "denoise",
    "denoise-learned",
    "denoise-learned-chroma-strength",
    "denoise-learned-strength",
    "denoise-strength",
    "denoise-tiers",
    "detail-clarity",
    "detail-dehaze",
    "detail-enabled",
    "detail-structure",
    "detail-texture",
    "display-curve",
    "display-note",
    "exposure",
    "gamut-warning",
    "grade-balance",
    "grade-big",
    "grade-changed",
    "grade-chose",
    "grade-double",
    "grade-hue",
    "grade-images",
    "grade-keys",
    "grade-move",
    "grade-press",
    "grade-range",
    "grade-release",
    "grade-reset",
    "grade-saturation",
    "grading-enabled",
    "grain-amount",
    "grain-enabled",
    "grain-kind",
    "grain-size",
    "highlight-fill",
    "highlight-fill-shown",
    "highlight-fill-takes",
    "highlights",
    "learned-retry",
    "learned-unavailable",
    "light-auto",
    "light-enabled",
    "local-clarity",
    "local-dehaze",
    "local-detail-enabled",
    "local-output-sharpen",
    "local-output-sharpen-radius",
    "local-output-sharpen-radius-own",
    "local-output-sharpen-threshold",
    "local-output-sharpen-threshold-own",
    "local-sharpen",
    "local-structure",
    "local-temperature",
    "local-texture",
    "local-tint",
    "local-wb-on",
    "local-wb-relative",
    "local-wb-relative-toggled",
    "local-wb-slider-reset",
    "local-wb-toggled",
    "look-fitted",
    "look-group-toggled",
    "look-hovered",
    "look-mismatch",
    "look-name",
    "look-note",
    "look-picked",
    "look-refit",
    "look-refit-asked",
    "look-removable",
    "look-remove-asked",
    "look-renamable",
    "look-rename-asked",
    "look-rows",
    "look-strength",
    "look-warning",
    "match-asked",
    "merge-again",
    "merge-again-shown",
    "merge-again-tier",
    "merge-running",
    "midtones",
    "mixer-band",
    "mixer-band-changed",
    "mixer-changed",
    "mixer-enabled",
    "mixer-hue",
    "mixer-luminance",
    "mixer-reset",
    "mixer-saturation",
    "noise-enabled",
    "noise-unavailable",
    "output-sharpen-amount",
    "output-sharpen-enabled",
    "output-sharpen-radius",
    "output-sharpen-threshold",
    "para-darks",
    "para-highlights",
    "para-lights",
    "para-shadows",
    "parametric-changed",
    "picture-mired-max",
    "picture-mired-min",
    "picture-open",
    "picture-tint-max",
    "picture-tint-min",
    "raw-input",
    "retry-learned",
    "saturation",
    "shadows",
    "sharpen",
    "sharpen-auto-radius",
    "sharpen-auto-threshold",
    "sharpen-iterations",
    "sharpen-measured-radius",
    "sharpen-measured-threshold",
    "sharpen-radius",
    "sharpen-threshold",
    "show-sharpen-mask",
    "source-note",
    "target-name",
    "temperature",
    "tint",
    "tint-amount",
    "tint-changed",
    "tint-color",
    "tint-enabled",
    "tint-hue",
    "tint-hue-text",
    "tint-image",
    "tint-keys",
    "tint-move",
    "tint-press",
    "tint-release",
    "tint-reset",
    "vibrance",
    "vignette-amount",
    "vignette-enabled",
    "vignette-feather",
    "vignette-midpoint",
    "vignette-place",
    "vignette-roundness",
    "wb-auto",
    "wb-preset",
    "wb-presets-shown",
    "wb-slider-reset",
    "wheel-guide",
    "whites",
];

#[test]
fn the_window_has_the_api_greycards_has() {
    let (stock, ours) = (stock(), crate::APP_SLINT);
    let (stock, ours) = (declared(&stock), declared(ours));
    let missing: Vec<_> = stock.difference(&ours).collect();
    assert!(missing.is_empty(), "not in Monocard's window: {missing:?}");
    let extra: Vec<_> = ours
        .difference(&stock)
        .filter(|(kind, name)| !OURS.contains(&(*kind, name.as_str())))
        .collect();
    assert!(extra.is_empty(), "only in Monocard's window: {extra:?}");
    assert!(stock.len() > 1000, "the parse found {}", stock.len());
}

/// A property or a callback that compiles and is bound to nothing says
/// nothing at build time. What Greycard's root binds, Monocard's binds
/// too, or the list above names it.
#[test]
fn nothing_greycards_window_binds_is_left_unbound() {
    let (stock, ours) = (unbound(&stock()), unbound(crate::APP_SLINT));
    let lost: Vec<_> = ours
        .difference(&stock)
        .filter(|name| !DROPPED.contains(&name.as_str()))
        .collect();
    assert!(
        lost.is_empty(),
        "bound in Greycard's window alone: {lost:?}"
    );
    let stale: Vec<_> = DROPPED.iter().filter(|n| !ours.contains(**n)).collect();
    assert!(stale.is_empty(), "listed and bound after all: {stale:?}");
}

/// The chords `text` compares the pressed one with.
fn chords(text: &str) -> BTreeSet<String> {
    let mark = "chord == \"";
    text.match_indices(mark)
        .filter_map(|(at, _)| {
            let rest = &text[at + mark.len()..];
            rest.find('"').map(|end| rest[..end].to_string())
        })
        .collect()
}

/// The chords of Greycard's window that Monocard's leaves out, on purpose:
/// none. W, the white balance pipette's, and S, the color proof's, are
/// taken and do nothing, so neither falls through to another key.
const DROPPED_CHORDS: [&str; 0] = [];

/// Every chord Greycard's key handler takes, Monocard's takes too, or the
/// list above names it; and Monocard's takes no chord of its own, so the
/// table of `keys.rs` and the keys sheet are true of both. Its views' keys
/// (A, B, S, Z, C) are `Mono.key`'s, ahead of the chords.
#[test]
fn the_window_takes_the_chords_greycards_takes() {
    let (stock, ours) = (chords(&stock()), chords(crate::APP_SLINT));
    let lost: Vec<_> = stock
        .difference(&ours)
        .filter(|c| !DROPPED_CHORDS.contains(&c.as_str()))
        .collect();
    assert!(lost.is_empty(), "not taken by Monocard's window: {lost:?}");
    let own: Vec<_> = ours.difference(&stock).collect();
    assert!(own.is_empty(), "taken by Monocard's window alone: {own:?}");
    let stale: Vec<_> = DROPPED_CHORDS
        .iter()
        .filter(|c| ours.contains(**c))
        .collect();
    assert!(stale.is_empty(), "listed and taken after all: {stale:?}");
    assert!(stock.len() > 60, "the scan found {}", stock.len());
}
