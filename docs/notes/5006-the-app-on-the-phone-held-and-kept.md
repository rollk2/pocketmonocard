# §5006. The app on the phone: held up, and a develop that resumes

2026-12-15. Follows §5005. Before more tools, whether the app holds up in
use on the phone (Xperia 10 VII), and how much of the full develop's
time can go without changing what it makes.

## Held up

**Every raw on the phone.** `examples/soak.rs` runs the app's path
(open, the whole picture, the loupe with the profiled denoise, the
whole again, an export of every tenth) over all 264 DNGs on the phone,
one engine, one session of twelve minutes: no error and no panic. The
34 GR IV Monochrome frames all went through; the 230 GR III color ones
were refused as not monochrome in under half a second each. Open 0.4 s,
the whole 2.1 to 3.0 s, the loupe 1.4 to 1.8 s, an export 0.7 to 0.9 s
from the kept develop. The process came back to 58 to 73 MB after each
frame, peaking at 1.2 GB within a develop; the phone's thermal status
stayed at 0 throughout.

**The app's life.** With a frame open: turned to landscape and back,
sent home with a critical trim of memory and brought back, killed and
started again (it comes back empty, the edit on disk), and 1500 monkey
events: no crash, no ANR.

Two things the reading of the code found, now fixed:

- A panic under the engine's lock, which UniFFI hands the app as an
  error, poisoned it, so that every call after failed until the app
  restarted. The lock now lets the frame go and clears the poison
  (`Engine::session`), and a test holds it.
- Each model made an engine, so an activity made again in the same
  process set the engine's folders a second time under the first
  engine's threads. The app keeps one engine a process (`Engines`), and
  a model let go closes its frame, whose descriptor it closes.

## Where the time goes

`simpleperf` on the phone, R0000033 under the profiled denoise: the
non-local means' `nlm::pass` 49 % of the samples, the wavelets' `tap`
26 %, the diffuse 3 %, nothing else above 2.5 %. Both hot loops are
already vectorized on aarch64 (NEON `.4s` in their bodies), already
spread over the cores, and already shaped by measured passes (the
offsets in pairs, a polynomial `exp2`, subnormals kept out). No change
there was found that keeps their output and saves much.

## A develop that resumes

The walk keeps the picture at its `Keep` points and resumes the next
walk of the same input after the last step whose edit is the same
(architecture §2); `mono::develop` starts each from an empty `Kept`.
The app's session now walks with a `Kept` of its own, and the loupe
with another, so a move of anything after the denoise resumes past it.
`examples/kept_bench.rs`: on the phone, the local contrast moved under
the profiled denoise develops in 3.26 s resuming against 23.76 s from
nothing, the plane the same to the bit.

`examples/mem_bench.rs`, the engine through a session on R0000033:

| Step | Time | RSS after | Peak |
|---|---|---|---|
| open | 0.51 s | 120 MB | 209 MB |
| the whole | 3.08 s | 321 MB | 1101 MB |
| profiled denoise | 13.52 s | 509 MB | 1289 MB |
| local contrast, resumed | 3.35 s | 513 MB | 1293 MB |
| exposure, the finish alone | 0.33 s | 513 MB | 1293 MB |
| loupe on | 1.60 s | 590 MB | 1293 MB |
| denoise strength in the loupe | 1.23 s | 589 MB | 1293 MB |
| the whole again, a new denoise | 13.74 s | 512 MB | 1293 MB |
| export | 0.97 s | 509 MB | 1293 MB |
| close | | 67 MB | |

The kept points hold about 190 MB while a frame is open and go with it;
the peak rises from 1.2 to 1.3 GB. The denoise itself went from 23 s to
13.5 s, since the steps before it resume too. In the app, the contrast
equalizer moved under the denoise developed in 3.75 s; the app's RSS
stood at 744 MB.

What stays slow: a frame opened under a denoise develops cold (23.7 s),
and a change to the denoise itself denoises the whole frame again
(13.7 s). The loupe is where a denoise is set.
