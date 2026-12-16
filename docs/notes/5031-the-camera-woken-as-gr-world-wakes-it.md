# §5031. The camera woken as GR WORLD wakes it

2026-12-16. §5030 found that the camera's power, written 1, does not
turn a GR IV on: off, it reads 1 already. GR WORLD does turn it on, so
the user asked to read what it sends.

## Read in Bluetooth's log

With Android's Bluetooth HCI snoop log on, the camera off and GR WORLD
left to connect, the log of a bug report (`btsnoop_hci.log`) held every
ATT request GR WORLD made. Its handles named by the app's own GATT
discovery (a characteristic's `instanceId` is its handle), GR WORLD:

1. writes the WLAN network type, 1 (handle 309, `9111CDD0-…`), as the
   app does (§5025);
2. reads the camera service's characteristics, among them the power
   (handle 235, `B58CE84C-…`), 1, and the operation mode (handle 246,
   `1452335A-EC7F-4877-B8AB-0F72E18BB295`), 2;
3. writes the operation mode, 1;
4. asks for notifications of about ten characteristics.

The operation mode, in the community's profile: 0 capture, 1 playback,
2 BLE startup, 3 other, 4 power-off transfer. A GR IV off is in BLE
startup, its power 1 all the same, which is what §5030 read; set to
playback it starts, and playback is where it serves its photos
(`/v1/props` gives `operationMode` `playback`).

## In the app

`CameraBle.wake` writes the network type, then reads the operation
mode and, where it is 2, writes 1, in GR WORLD's order; a camera
already on is written nothing more. The user allowed this write;
camera-connection.md says so. The notifications GR WORLD asks for were
not needed.

## On the phone

The GR IV Monochrome 1.11 switched off, GR WORLD stopped, the app's
button: the camera started, in playback, and the app joined its
network and read it, its model and battery shown, in 22 s from the
press; `/v1/props` gave `operationMode` `playback`.
