# §5020. An installable release

2026-12-15. Until now the app was a debug build: unsigned for release,
debuggable, slower to start, not fit to hand to anyone. This section
makes a signed release that installs as the phone's Pocket Monocard,
with an icon, a version, and an About screen carrying its license and
its notices.

## The key, out of the repository

The release is signed with a key of its own, chosen with the user: an
RSA 4096 key in a PKCS12 store at `~/.android/pocketmonocard-release.jks`,
alias `pocketmonocard`, valid to 2054, its password random and kept in
`~/.gradle/gradle.properties` (`POCKETMONOCARD_STORE_FILE`,
`POCKETMONOCARD_STORE_PASSWORD`, `POCKETMONOCARD_KEY_ALIAS`), both
files readable by their owner alone. Neither is in the repository.
`app/build.gradle.kts` reads the three properties; without them it
makes no signed release, and `scripts/android.sh release` says so.

Android installs an update only under the key the app was installed
with. A lost key means the app uninstalled before the next one goes
on, and its edits, in the app's private storage, with it. The key and
its password want a copy kept somewhere else.

## Debug beside release

The debug build is now its own app, `io.github.rollk2.pocketmonocard.debug`,
named "Pocket Monocard (debug)", with its own edits: a test build never
installs over the release nor reads its edits. The phone's earlier
Pocket Monocard was a debug build under the release's id, signed with
the debug key, so the first release goes on only once it is
uninstalled.

The release is not shrunk: UniFFI's Kotlin reaches the engine through
JNA, which finds its classes by reflection, and R8 would want rules for
every one of them. The engine's library is the same release build the
debug app carries.

## The icon

An adaptive icon drawn for the app: a grey card of seven tonal steps,
black to white, on a dark ground, within the safe zone; its monochrome
layer, for themed icons, the card's outline and every other step.

## About, the license, the notices

The gallery's About shows the version, the license and the source's
address, and opens the GPL's text and the third-party notices from the
app's assets. The app carries mono-tone's film module, GPL-3.0-only
(§738), so the app as a whole is under version 3 of the GPL; its own
code is GPL-3.0-or-later.

`scripts/android-notices.sh` writes the notices for each release:
`android/notices/pocket-monocard.txt` (the app, its Android libraries:
Kotlin, AndroidX and Compose under Apache-2.0, JNA taken under
Apache-2.0, UniFFI's generated Kotlin under MPL-2.0), Monocard's
notices, the code Greycard ported, then cargo-about over
android-engine's own tree for aarch64-linux-android, with the
repository's `about.toml` (its accepted licenses and clarifications,
its targets put to the phone's) and `android/notices/crates.hbs`, and
the other notices `packaging/notices/crate-notices` names for crates
that tree builds, each checked by its sum. cargo-about is the version
`scripts/notices.sh` pins.

## On the phone

`scripts/android.sh release` made a 66 MB APK signed with the key
(`apksigner`: CN=Pocket Monocard, O=rollk2), version 0.1.0, not
debuggable. The earlier app's six edits were copied off the phone, the
app uninstalled, the release installed beside the debug app. Both show
in the launcher under the card. The release's gallery listed the 29
monochrome DNGs; About showed its version and opened the notices; R0000327
opened reduced in 2.4 s, then whole; Exposure moved to +1.35 EV on the
GPU in 0.06 s and undid.
