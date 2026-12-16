# §5025. The camera's Wi-Fi over Bluetooth

2026-12-16. §5023 found the GR IV's Wi-Fi to be GR WORLD's: GR WORLD
turns it on over Bluetooth and takes it back while it runs, and the
camera shows its network's password nowhere. The user decided the app
turns the Wi-Fi on itself, over Bluetooth, so neither GR WORLD nor a
typed password is needed. camera-connection.md forbade every Bluetooth
write; it now allows this one, by that decision.

## The profile

From the community's reading of the GR II and GR III's Bluetooth
profile (dm-zharov/ricoh-gr-bluetooth-api, sniffed between camera and
app; Ricoh publishes much of the same profile for the THETA), which the
author of Grid, an iOS app, reports as the same on a GR IV 1.11, the
user's firmware:

| What | UUID | Use here |
|---|---|---|
| WLAN Control service | `F37F568F-9071-445D-A938-5441F2E82399` | |
| Network type, sint8: 0 off, 1 access point | `9111CDD0-9F01-45C4-A2D4-E09E8FB0424D` | written: 1 |
| SSID, UTF-8, NUL-padded | `90638E5A-E77D-409D-B550-78F7E1CA5AB4` | read |
| Passphrase, UTF-8, NUL-padded | `0F38279C-FE9E-461B-8596-81287E8C9A81` | read |

The camera wants a pairing once (its pairing mode), which is the
phone's, not an app's: GR WORLD's serves. No source describes another
handshake before the WLAN write, nor a camera locked up by it; all say
the profile is unofficial and may change with a firmware.

## What the app does

`CameraBle`: the GR cameras among the phone's paired devices, by name
(`GR_` and six letters and digits); a GATT connection to the first; the
network type written 1; the SSID and passphrase read. The camera screen
then fills the name and password, keeps them, and asks Android for the
network as §5023 does. The Bluetooth link stays open while the app is on
the camera's network, a camera that loses its Bluetooth peer having
turned its Wi-Fi off when GR WORLD lost its own, and is closed with it.
Nothing else is written: not the network type 0, not the camera's power.

The permission is `BLUETOOTH_CONNECT` alone ("nearby devices"): the
camera is taken from the paired devices, with no scan, so no location
is asked, as the user wanted. Typing the name and password stays, for
a camera not paired.

## Two cameras paired

The phone was paired with two GR cameras, the user's GR IV Monochrome
(`GR_ME05ABF`) and another (`GR_D42163`); the first try took the first
of the list, the other one, and timed out. Where several are paired the
screen now lists them to choose from, and keeps the choice.

## On the phone

The GR IV Monochrome 1.11 on, GR WORLD stopped, the app's button: the
write was taken, the network name and password read, the network
joined without Android asking again, and the camera read, in 9 s from
the press. The camera closed the Bluetooth link soon after, and its
Wi-Fi stayed: thirty seconds on, its thumbnails loaded and `/v1/ping`
answered. Three photos (about 100 MB) imported with the screen turned
off as the batch began, the phone asleep throughout: all written in
11 s (§5023's wake and Wi-Fi locks). The test copies were deleted after;
the user's imports were left as they were.
