# h17: Pacer late-slot recovery

The patch changes only `OutputTimeline::schedule` and its tests in `pacer.rs`.
When a frame is at least one slot past its target, its deadline is now
the later of availability and the last submission plus 0.75T. The clock
uses the latest elapsed grid slot as phase. If minimum spacing delays a
following output, that delay does not move the grid.
Interpolant headroom still seeds the first slot, but it no longer pushes
an established phase ahead of the output deadline.

At 120 Hz, T = 8.333 ms. With the previous grid slot at 0 ms and the
next target at 8.333 ms, a frame 2.1T past target arrives at 25.833 ms.
The old pacer held it until 33.333 ms. The patch schedules it at
25.833 ms, then returns to the grid at 33.333 ms (a 7.500 ms gap) and
continues at 41.667, 50.000, and 58.333 ms if those frames are ready.

The only updated existing test is `late_submissions_skip_the_short_catch_up_slot`.
Its late-frame assertion now expects readiness instead of the old rounded
deadline. The minimum-spacing and expired-slot assertions are unchanged.
New tests cover both 60-to-120 and 60-to-165 pacing, minimum spacing,
four recovery intervals, grid return, and the late interpolant phase cap.

`git apply --check --whitespace=error` passed. A Python timing model checked
the before/after cases and replay interval bounds. The patch was not applied;
Cargo and GPU validation were not run. Admission and queue defaults are unchanged.
