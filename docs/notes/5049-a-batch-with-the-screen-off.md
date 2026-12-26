# §5049. A batch with the screen off

2026-12-26. The brief: import a batch of at least twenty photos with
the screen off, and fix what fails. Not done: the camera could not be
reached. The camera screen's wake over Bluetooth timed out ("Could not
wake GR_ME05ABF: Timed out waiting for 15000 ms"), Android listing the
camera as bonded but not connected, no advertisement found: the camera
was off or out of reach while the list was worked through, and nothing
from here turns it on.

What was looked at instead, the code of a batch with the screen off
(§5023): it runs in a foreground service of type data sync, which
keeps the process; it holds a partial wake lock (six hours at most) and
a low-latency Wi-Fi lock while it runs; the camera's network is asked
for by the process-wide `CameraLink`, not the activity, so the screen
going off and the activity stopping do not let it go; the local
network permission is asked at Connect. None of that wants the screen.

One weakness was plain: a file whose transfer was cut short (a socket
timeout, a reset, the radio dozing a moment) was counted failed and
the batch went on, so a screen-off batch could end with a few files
missing and nothing to say why but the error. Each file is now tried
once more, after two seconds, when the failure is a network one (an
`IOException` that is not the camera's own error) and the camera is
still joined; the camera refusing, a card taken out, and Stop are not
tried again. Built and installed; not run against the camera.

To try when the camera is at hand: twenty photos or more chosen, the
screen turned off with the power button at the first file, on again
after the notification says it is done; every file imported, the
ledger holding each, the notification gone.
