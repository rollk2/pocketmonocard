# §5009. The full develop in the background

2026-12-15. Follows §5007, which left a move made while a full develop
ran (an open, Fit, a step under the denoise) waiting up to 15 s behind
it on the engine's one thread.

## Off the engine's lock

The full develop no longer runs under the frame's lock. One worker
thread (`android_engine::background`), with a rayon pool of its own,
half the cores, walks the whole frame with the session's kept points
(`Kept`, now shared behind a lock). `Engine::full_picture` asks for the
current edit's develop and waits on it without holding the frame, so
the moves meanwhile are shown as ever: from the kept develop, the
reduced one, or the loupe. A step recorded (`set_value`, `set_curve`,
`set`, undo, redo) now answers at once with `quick_picture`'s picture,
and the app asks `full_picture` beside it, off the engine's thread.

## Given up, or not

Each change of the edit is a new generation, with the steps its develop
walks. A walk under way whose steps are the newest's goes on and serves
it: an exposure moved during the denoise changes no step, and the
develop already walking is the one it wants. A walk of other steps is
no longer waited on (its wait ends with none at once) and gives way
before its next stage, through the engine's own `Hold::give_way`; what
it made is let go, but the points it kept stay, and the next walk
resumes from them. Inside a stage it cannot stop: the profiled denoise,
13 s of one stage on the phone, runs to its end. That would want the
engine's denoise to look at a flag between its tiles.

A picture that lands after a move shown since it was asked is not put
over that move (the app counts its moves); the develop is kept all the
same, and the next move finishes from it.

## On the phone

R0000033, `examples/background_bench.rs`:

| Time | What |
|---|---|
| 1.58 s | the profiled denoise recorded, its picture reduced |
| 5.32 s | exposure moved meanwhile, shown in 2.71 s (reduced) |
| 8.15 s | exposure recorded, shown in 2.81 s |
| 16.93 s | the full develop asked before lands, and serves the newer edit |
| 17.30 s | the newer edit's picture, exact, from the kept develop |

The moves ran beside the denoise at about 2.7 s, against about 2 s
with nothing behind them and 13 s of waiting before.

In the app, R0000033 opened under its denoise showed its reduced
picture 7 s after the tap, as the panel's slider for exposure was moved
at once: the moves were shown while the cold full develop ran, each in
4.8 to 5.6 s, slower than in the bench, since the app's queue had a
release to record behind them and both pools shared the eight cores.
The full develop landed 37 s after the tap, its picture exact (0.52 s).
## How wide the pool

`examples/background_bench.rs` again, the pool's width set by hand, two
rounds taken in turn. The phone was on its battery with 1.8 GB free and
2.6 GB in swap, so every time is longer than in the table above, which
ran on a fresher phone; the rounds agree with each other.

| Pool | A move shown | A step shown | The full develop lands |
|---|---|---|---|
| 6 threads | 3.5 to 3.7 s | 3.5 to 4.4 s | 24.9 to 25.0 s |
| 4 threads | 3.5 to 4.0 s | 2.9 to 3.2 s | 25.8 to 26.1 s |
| 3 threads | 2.8 s | 2.7 s | 31.4 to 31.7 s |

The Snapdragon 6 Gen 3 has four big cores and four little ones: past
four threads the develop gains a second, and the moves lose about as
much; at three the moves run as fast as with nothing behind them, and
the develop takes a quarter longer. The pool is half the cores.

