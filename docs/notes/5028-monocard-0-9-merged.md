# §5028. Monocard 0.9 merged

2026-12-16. Fourteen commits of Monocard's upstream, 0.8.0 and 0.9.0,
merged into the fork: Monocard's own window, its panels by darkroom
stage, one camera window. The fork's notes moved out of upstream's way
first (§5027).

Two conflicts. `docs/notes.md` took both: upstream's §752 and §753,
then the fork's sections. A test of the USB card in greycard-ui, where
the fork had made its cleanup go through `testing::remove_dir_retry`
(§5026) and upstream added a check of a folder chosen by hand: upstream's
test kept, its cleanup through `remove_dir_retry` too.

The app reads Monocard's panels by name. The panels are now LOOK,
BASIC, FILM, PRINT, LIGHT, DETAIL, FINISH, ADVANCED and VIEW, and
HIGHLIGHTS is gone: its edge inpaint went to ADVANCED, beside the
display transform and the raw denoise, and Whites in BASIC is the
highlights' shoulder. The app's develop panels are now BASIC, LIGHT,
DETAIL and ADVANCED (`panels::DEVELOP`); the look, the film, the print
and the finish stay out, as before.

After the merge: android-engine's tests, 24 with a real raw; mono-ui's;
greycard-core's check of bare folder removals; greycard-engine's suite
with `mono`; greycard-ui with `mono-usb` checked; the app built.
