# §5030. The camera off stays off

2026-12-16. §5026 had the app turn a GR IV on over Bluetooth before its
Wi-Fi: read the camera's power (`B58CE84C-…`, in the camera service
`4B445988-…`), write 1 where it read otherwise. Tried on the phone, the
GR IV Monochrome 1.11 switched off, GR WORLD stopped.

## What the camera did

- Its Bluetooth answers while off, as `bleEnableCondition`
  `enableAnytime` said (§5022), but the first link after a while idle
  drops while its services are read (status 8, the link's supervision
  time out, about 5.5 s in); the next link takes. `CameraBle.wake` now
  asks again, three times at most, where the link drops before the
  services are read.
- Off, the camera reads its power as 1, on. Written 1 all the same, a
  second try with the user's leave: the write was taken, and the camera
  stayed off. The WLAN network type written 1 was taken too, and the
  network's name and password read, but no network came up, and the
  camera closed the link some seconds later (status 19).

So a GR IV off cannot be turned on from the phone this way. The power
write is taken out again: the app writes nothing but the network type,
and the camera screen says the camera is to be turned on by hand.
camera-connection.md allows that one write again.

## A link kept

The app closed the camera's Bluetooth link itself as it asked for the
camera's network: `CameraLink.connect` began with `disconnect`, which
closes the link too. A camera that loses its Bluetooth peer may turn
its Wi-Fi off, as it did when GR WORLD lost its own (§5023). Joining
the network now lets go of an earlier network request alone, and the
link stays while the app is on the camera's network.

## On the phone

The GR IV turned on by hand, GR WORLD stopped: the first two links
dropped (status 8, then 133) and the third took; the network type
written, the name and password read, the network joined with the link
kept, and the camera read, its model and battery shown, in 18 s from
the press. `/v1/ping` answered after. A try that failed the same way as
with the camera off was the camera gone to sleep by itself while the
phone was away: it is to be on when the button is pressed.
