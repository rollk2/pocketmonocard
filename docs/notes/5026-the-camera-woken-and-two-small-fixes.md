# §5026. The camera woken, and two small fixes

2026-12-16. Four items the user approved after 0.3.0 (§5025): the camera
turned on over Bluetooth when it is off, GR WORLD named when it takes
the camera's Wi-Fi back, and two fixes, the contrast equalizer's labels
and the tone curve's left edge.

## The camera woken

The GR IV keeps its Bluetooth while off: its `/v1/props` gives
`bleEnableCondition` as `enableAnytime` (§5022). The community's profile
(dm-zharov/ricoh-gr-bluetooth-api) has its power in the camera service
(`4B445988-CAA0-4DD3-941D-37B4F52ACA86`), characteristic
`B58CE84C-0666-4DE9-BEC8-2D27B27B3211`, sint8: 0 off, 1 on, 2 asleep.
`CameraBle.wake` now reads it first and, where it is not 1, writes 1,
waits four seconds for the camera to start, then turns the Wi-Fi on as
§5025 does; a camera already on is written nothing more than before. The
user allowed this second write; camera-connection.md says so. It waits
on a try with the camera off.

## GR WORLD

An app cannot see that another runs without the usage-access
permission, which is not asked for this. Two marks stand for it: GR
WORLD installed (looked for by its package, declared in the manifest's
`queries`), and the camera's network lost within thirty seconds of
being joined, which is what GR WORLD did in §5023. The screen's note
about GR WORLD shows only where it is installed, and a network lost
that soon says GR WORLD takes it back and is to be stopped.

## The contrast equalizer's labels

Fine and Coarse were under the bars, where the tools' panel ended
(§5018): they are above them now.

## The tone curve's left edge

A press left of a first point at input 0 put a second point on input 0
(§5008), in mono-ui's editor, which the app and the desktop share; the
engine tidied the curve after. `mono_ui::curve::press` now takes the
nearer neighbour where a new point has no room, its neighbours closer
than two gaps: a press at the left edge takes the first point, and no
curve has two points on one input. A press at the right edge still has
room, a gap before 1. A mono-ui test covers both edges and a crowded
middle; android-engine's test of the editor now expects the first point
taken, and keeps its check of the engine's tidying with a doubled curve
handed in.

## Four tests that failed before

Four tests failed with and without §5019's change. Tidied:

- greycard-core's `no_test_removes_a_folder_bare` found four bare
  `remove_dir_all` in greycard-ui's USB tests. The three that clean up
  after a test go through `testing::remove_dir_retry`; the one that
  clears what an earlier run under the same process id left says why
  on the line above, as the check allows.
- Three of greycard-engine's tests fail only when its whole suite runs
  with the `mono` feature, which Monocard's CI does not do (it runs the
  engine's `mono` tests alone under it): with Monocard's develop built
  in, a monochrome raw takes its own stages, with no highlight fill to
  skip, and a frame is written Monocard's sidecar, not Greycard's. The
  two highlight-fill tests leave out their monochrome case under
  `mono`; the older-build crop test, all about Greycard's sidecar, runs
  without `mono` alone. Without `mono` all three run as before, every
  case; with it, the engine's whole suite passes, 708 tests.
