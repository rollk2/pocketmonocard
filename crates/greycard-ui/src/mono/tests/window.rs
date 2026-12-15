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
const DROPPED: [&str; 3] = [
    // The cull view has no sections: its rows are the bars' and the menus'.
    "cull-order",
    // The mono panels have their own order, `Mono.sections`.
    "develop-order",
    // One channel has three scopes: the histogram, the wave, and the raw.
    "scopes",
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
