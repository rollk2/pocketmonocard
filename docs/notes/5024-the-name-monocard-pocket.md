# §5024. The name Monocard Pocket

2026-12-16. The user renamed the app Monocard Pocket, from Pocket
Monocard (§5002). What a user sees takes the new name: the launcher, the
app's screens, its notices (`android/notices/monocard-pocket.txt`), the
debug build's "Monocard Pocket (debug)", and the default folders, now
Pictures/Monocard Pocket for exports and DCIM/Monocard Pocket for
imports (§5021); files already written stay where they are, and a
destination chosen in Settings is kept.

What a user does not see keeps the first name, so the phone takes the
renamed app as an update of the one installed, its edits and its import
ledger with it: the application id `io.github.rollk2.pocketmonocard`
and the Kotlin package, the repository `rollk2/pocketmonocard`, the
release key, the theme's resource name. The ledger's file is saved as
`monocard-pocket-imports`, and one saved under the first name is still
read. The notes before this section keep the name they were written
under.

Version 0.2.0, code 2: the first release with the two destinations and
the import from the camera over Wi-Fi (§5021 to §5023).
