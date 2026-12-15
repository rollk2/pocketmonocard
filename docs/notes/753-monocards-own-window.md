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

## The frame, built

With a root of its own, the frame of §752 is in Monocard's window, and
Greycard's is untouched by it.

- **Left pane.** The library's lists show in every view: ROOTS,
  FOLDERS, COLLECTIONS, EXPORT QUEUE, and METADATA, under the navigator
  in the Loupe. The pane's model already held the eight lists in one
  order (`panel::order::pane_order`), and `left-shown` chose by view;
  Monocard's `left-shown` does not. Import, Export, and Camera are at
  the pane's foot.
- **History tab.** PRESETS, SNAPSHOTS, and HISTORY are a fifth tab of
  the right pane, built there with the bindings they had in the left
  pane. `panel-tab` takes the name "History" with no change in Rust:
  the handlers ask what the tab is not.
- **Marks, View, and the foot.** `mono-ui/ui/frame.slint` is back from
  commit 1cc5addd: `MarksBar` under the tabs, `ViewButton` and
  `EditFoot` at the foot. The view switches are rows of
  `panel::PANELS` under `panel::VIEW`, which is not in `panel::NAMES`,
  so no panel shows them. Cull is no tab: the last mark, the View
  menu, and C turn the cull view on.
- **Export.** The sheet opens short. Greycard's sheet has `fold-words`
  and `file-line` for it, and folds nothing while a window gives no
  words. PRESETS has `has-sync`, which Monocard sets off.

## The bars, the left tabs, and the cull view

- **Top bar.** Across the window: Library and Loupe, the compare of
  the cull view, After, Before, and Split, and the View menu. The
  root's layout has the bar's height as padding, and what the root
  places by its own coordinates (the left pane, the grid, the pane
  edges, the arrows, the loading card) starts under it (`top-h`).
- **Photo bar.** Under the photo, in a layout with the viewport, and
  under the grid: the marks, the turn, the crop, the cull view, a menu
  for the rejects and Delete, the zoom, and Fit (`MarksBar`). The marks
  row under the tabs and Fit at the foot are gone. The zoom is two
  steps and the window's zoom text, not a slider: the `App` has no
  zoom number to bind one to, and a new property would be one more
  thing for both roots to declare.
- **Left tabs.** Folders, Filter, and Metadata (`left-tab`). Filter is
  Greycard's `FilterBar`, bound as the CULLING section bound it.
  Settings, Help, and the report are one row; the report is the bug
  button, and an item of Help.
- **The cull view has no section.** The camera's JPEG or the developed
  picture and Move on are in the View menu, the compare in the top
  bar, the turn and the rejects in the photo bar, the filter and the
  metadata in the left tabs. `CullSection` is not built. The rejects
  are a menu of the photo bar, not items of the photo's menu, which is
  Greycard's file.
- **Versions.** The History tab makes a new version, from this edit or
  from the original. Rename, swap, delete, and compare stay in the
  photo's menu alone: they act on the photo the menu was opened on.
- **Pruned.** The color sections are out of the root: 624 lines. The
  unbound test's list names the 191 properties and callbacks that only
  they bound.

Still in the root and unused in Monocard: the match sheet and the
look's rename and remove sheets, which Rust may still open, and the
import sheet, which a build without `mono-usb` uses.
