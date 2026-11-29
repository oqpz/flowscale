# h24: Reuse the back-buffer UAV for overlays

- Root cause (h16 #6): the live FPS/cursor compositor created a new
  back-buffer UAV even though upscaling already used the swapchain cache.
- The patch passes that same UAV to the compositor. The existing texture-based
  APIs still create their own view for callers that do not supply one.
- The borrowed view never enters overlay scratch state. Core releases its
  local handle before pacing/Present, the existing swapchain cache clears
  before ResizeBuffers, and a recreated swapchain starts with an empty cache.
- D2D already redraws only when the displayed rounded digits change or its
  text cache needs rebuilding. No timer or change to what is drawn.

Verified with a strict patch dry run against current sources and a static
check of UAV reuse and the text redraw guard. The patch was not applied.
No Cargo, Clippy, or GPU runs; runtime resize and device loss were not tested.
No new unit test: the change is D3D view wiring, not new CPU-side logic.
