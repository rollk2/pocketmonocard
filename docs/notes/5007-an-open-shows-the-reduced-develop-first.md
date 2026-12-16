# §5007. An open shows the reduced develop first

2026-12-15. Follows §5006, which left a frame opened under a denoise
showing nothing for 23.7 s while its full develop ran cold.

`Engine::quick_picture` gives the current edit's picture without
waiting on a full develop: the exact one where the kept develop serves
it or the loupe is on, else the reduced develop's, the edit's
thumbnail at 2048 (`Picture::exact` false). The app shows it at an open
and coming back from the loupe (`set_loupe(None)` answers it too), then
asks `Engine::picture`, the full develop, and puts its picture in place
when it lands; the label says the full one follows meanwhile.

On the phone, R0000033 opened again under its edit with the profiled
denoise (`examples/mem_bench.rs`): open 0.34 s, the reduced picture
1.98 s, the full develop 15.41 s after. A picture is on the screen
2.3 s after the tap, not 15 to 24.

The reduced develop leaves the profiled denoise out (`Skip::Reduced`),
so the first picture is the frame unsmoothed for those 15 s; the rest
of the edit is in it. Moves made meanwhile wait behind the full
develop on the engine's one thread, as every call does.

In the app on the phone: R0000033 under its profiled denoise showed its
reduced picture (2.83 s in the engine) and the full one 25.45 s later.
A loupe and Fit with nothing moved between came back exact in 0.49 s,
the whole frame's develop still kept.

