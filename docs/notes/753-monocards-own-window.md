# §753. Monocard's own window

2026-12-15. After §752: the frame it designed did not belong in
Greycard's window as more `Mono.only` conditions.

## The cut

Monocard has a root of its own, `crates/mono-ui/ui/app.slint`, compiled
by a new crate, `mono-slint`. Greycard's window, `greycard-slint`, has
no mono in it again: no `Mono` global, no import from `mono-ui`, and no
`mono` feature.

The Rust side did not change. `greycard-ui` drives a generated `App`,
and both crates generate one with the same properties, callbacks, and
functions. `src/main.rs` takes it from `mono_slint` under the feature
`mono-window`, which `mono` turns on, and from `greycard_slint`
otherwise. `greycard-slint` is the optional dependency of the default
feature `stock-window`, so `--no-default-features --features mono-usb`
compiles one window, not two. Without that flag both compile and
Monocard's is used.

### Why a copy, and not a shared base

The plan was a base component, `AppApi`, with the declarations, which
each root would inherit. Slint 1.19 does not put a base's declarations
on the generated API: `check_public_api` marks the root element's own
`property_declarations` only, and the inlining pass copies the base's
with `expose_in_public_api: false`
(`i-slint-compiler/passes/check_public_api.rs`, `passes/inlining.rs`).
So each root declares its own API, and Monocard's root began as a copy
of Greycard's with each condition resolved to Monocard's side.

Two tests hold the copy to its source
(`greycard-ui/src/mono/tests/window.rs`):

- The two roots declare the same properties, callbacks, and functions.
  Monocard's alone has `camera-show`.
- A property or a callback bound to nothing compiles without a word.
  Whatever Greycard's root names as `root.NAME` and Monocard's does
  not is a lost binding, unless the test's list has it. The list has
  `develop-order` and `scopes`, which the mono panels replace.

### What Greycard's panels take from another window

The panels and sheets are still Greycard's files, which Monocard's root
imports. Where one needs to differ, it takes a neutral value:

- `edition.slint` has a global, `Edition`, which a window sets as it
  opens: `monochrome` (no color tool; the grey accent), the figures'
  face, the profile row's name, and the words of the sidecar, sync, and
  presets notes. Greycard's window sets none. The theme, the lens
  panel, the mask panel, the photo's menu, and the export and settings
  sheets read it.
- The export sheet has `channels-hint`. The settings sheet has
  `library-extras` and `editing-extras`, rows a window adds
  (`SettingsExtra`: a toggle, a note, or a button), `covered` with
  `cover-closed`, and its children under the version in About.
- The viewport and the grid take children: Monocard's splash, split
  handle, and zone legend.
- The panel's head (`panel/scopes.slint`) could not take the raw
  histogram as a child, because Slint allows no `@children` in a
  conditional element. Monocard has its own copy, `mono-ui/ui/head.slint`.

### Tests

The tests of `greycard-ui` are the bin's, and the bin has one window.
Greycard's UI tests run in a build without the feature. A build with it
runs the `mono::` tests, which is all it is checked for: the stock
tests there meet Monocard's window. `mono::tests::capture_the_window`
draws the window to `MONOCARD_CAPTURES`.

The translations are one catalog. `mono-slint/build.rs` sets the domain
to "greycard" and bundles `translations/`, as `greycard-slint`'s does.
