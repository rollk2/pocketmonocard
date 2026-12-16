# §5033. Paired from the app

2026-12-16. The app needed GR WORLD once, to pair the camera with the
phone (§5025, §5031); the user wanted no app as a crutch. GR WORLD's
pairing was read in Bluetooth's HCI log, as its waking was (§5031),
the camera's pairing undone first.

## What GR WORLD does

GR WORLD asks for location to look for the camera; the camera does not.
Then the pairing is Android's own: LE Secure Connections, numeric
comparison (the phone's pairing request, IO capability keyboard and
display, the camera's display yes/no; public keys, confirm, random, the
DHKey checks, identity keys), the same code on both screens, "Execute
Pairing" on the camera and pair on the phone. After it GR WORLD writes
one thing: the phone's model ("XQ-FE54") to the paired device name
(`FE3A32F8-A189-42DE-A391-BC81AE4DAA76`, in the service
`0F291746-0C80-4726-87A7-3C501FD3B4B6`), which the camera shows for the
phone. The rest, the subscriptions to the camera's notifications, the
app has done without since §5025.

## In the app

The camera screen's "Pair a camera": with the camera in its pairing
mode, "Look for cameras" scans for advertisers named `GR_` (Bluetooth
scan declared `neverForLocation`, so no location is asked), and "Pair
GR_…" links to the camera, asks Android to pair (`createBond`), waits
for the pairing confirmed on both screens, then writes the phone's
model to the paired device name, with the user's leave. A pairing is
the phone's: once paired, the camera's connect button finds it among
the paired devices, as before.

## On the phone

The camera's pairing removed from the phone, GR WORLD closed: paired
from the app, the code confirmed on both screens, then "Connect to the
camera" started the camera, joined its network and read it. Version
0.4.4.
