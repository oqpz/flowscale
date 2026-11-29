# h20 — Frame-latency admission

The old path advanced phase/source/output ID before DXGI admission. A due ticket
got a 1 ms timeout and could be dropped without a submission. h17's late-slot
phase and spacing rules are already in the tree; the patch leaves them unchanged.

Both output paths plan on a copy of the timeline and settle admission before
committing. The wait is capped at one output interval, or less if the slot
expires sooner or a newer capture is already pending (the existing 1.5×
source-interval threshold). The budget rounds down to Win32 milliseconds; a
sub-millisecond budget polls once. An already-expired candidate does not move
phase. Eligibility is checked again after a signal, including for a capture that
arrived during the wait. An unused signal is carried to the next eligible ticket.

A DXGI timeout consumes the original slot once, logs `LatencyBackpressure`, and
increments the drop and timeout counters without recording a submission. An
expired ticket is dropped, not retried. A failed Win32 wait returns an error
without committing. Queue depth defaults are unchanged.

At 120 Hz, a due ticket has an 8.33 ms interval. If the queue stays full for
2 ms and the source remains useful, the old 1 ms wait drops it; the new 8 ms
wait can admit it at about +2 ms. That is admission time, not display time.

`git apply --check` passed against the current tree. The patch adds CPU-only tests
for the wait budget and expiry. Cargo, Clippy, tests, and GPU behavior were not
run; Claude owns that validation.
