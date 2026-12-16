# §5019. The profiled denoise given up part way

2026-12-15. §5009 left the full develop able to give way between its
stages only: a walk passed by an edit of other steps (the denoise's
strength moved while it ran) went on through the profiled denoise, 13 s
of one stage on the phone, before the newer edit's walk could start.
The user approved changing three of the engine's crates for it.

## Where it stops

The profiled denoise of a monochrome plane is greycard-core's
`denoise_plane`: the non-local means, in bands of 96 rows in parallel,
then the wavelet chain, a scale at a time. `denoise_plane_until` takes
a `stop` and asks it between batches of the means' bands and before
each wavelet scale; the first time it says so, the denoise ends with
none. `denoise_plane` is it with a stop that never says so.

`stop` is asked on the calling thread alone, never from rayon's: the
walk's `Hold` is not `Sync` (the prefetch's keeps a `Cell`), and the
question is the walk's to answer. So the means' bands go in batches of
twice the threads, each batch in parallel and the question between
them. Each band is its own work, so the answer is the same to the bit
whatever the batching: a test denoises a plane on one thread and on
eight, every method, and finds them equal and equal to
`denoise_plane`'s; another stops after none, one and two questions and
finds none each time, never asked again once told.

mono-denoise's `profiled_until` passes the stop through, and
greycard-engine's mono stage reads it from the walk's
`Hold::give_way_inside`, as the highlight fill already did between its
parts (`mono::On::give_way`). A stage that gave way answers
`Ran::GaveWay`, the plane left as it was, and the walk stops there with
`Stopped::GaveWay`, what it kept before the denoise kept. The learned
denoisers are not stopped; the app ships none.

The app's background worker answers `give_way_inside` as it answers
`give_way`: passed by an edit that wants other steps.

## Measured

`examples/interrupt_bench.rs`: R0000033 under the profiled denoise,
its full develop asked, the denoise's strength moved two seconds later
and the newer edit's full develop asked; the time from that ask to its
picture landing, the give-way inside on and off:

| where | off | on |
|---|---|---|
| Mac | 19.3, 20.1 s | 10.8, 11.2 s |
| phone | 35.7, 37.7 s | 20.8, 21.9 s |

On the phone the newer edit's picture lands about 16 s sooner: the
walk passed no longer finishes its denoise first.

In the app, R0000033 under Profiled, the strength moved, then moved
again two seconds later: the first full develop's wait ended at the
second move, passed, and the second one's picture landed 19.3 s after
it was asked, as the bench has it.

Of greycard-core's and greycard-engine's tests, four fail with and
without this change (a bare `remove_dir_all` in greycard-ui's USB code,
two of the highlight fill's frames, an older build's crop): not this
section's.
