# D3 proposal (Claude): flat-segment motion for avatar edges — critique wanted

## Evidence (C16, flick f=17, exact truth on linear-midpoint bench; dumps in Claude scratchpad fl17/flick-b100)
- Avatar true motion (0,-41) px (flat-shaded parts: head yellow, torso blue, legs green, arms yellow rotating ±25°/slow).
- Field in the avatar (final motion_tex, 4 px cells): head interior (0..7,-25..-30) = ground's vertical motion; head-top edge cells (39,-41),(43,-39) (vertical right, horizontal wrong); torso -33..-38; legs -32..-40.
- Per-pixel test at error pixels: an oracle pick from ±3 cells cuts error ~3x (head-top 57->20, torso-top 79->29, arm 38->10); picking by prev/curr colour agreement (frame_interp's criterion) does not (39 / 76 / 29); midpoint forward projection + agreement barely (50 / 75 / 34).
- So: synthesis selection is not the main fault; the field in flat regions is. Flat interiors match any offset (aperture); motion_smooth (SAD median) and motion_coherence (cost SAD25 + 0.04*min(|v-medoid|,6)) break ties toward the neighbourhood medoid, which near the avatar is ground. Edges then warp with the interior vector (-25 instead of -41) -> head-top notch, doubled torso-top edge, ragged arm edges (LS wins "avatar edges" in the real A/B).

## Proposal
A pass after coherence (flow res, 8x8 groups), "segment fit":
1. Cell colour = mean prev colour of the cell; flat cell = luma range in the cell < tau (0.02).
2. For a flat cell, gather vectors of cells within radius R (8 cells = 32 px) whose colour is within dc (0.06) of own AND that are textured-edge cells of that segment (own-colour cell with a strong colour edge inside: range > 0.1), each edge cell contributing only the component normal to its edge (x from vertical edges, y from horizontal edges).
3. Segment vector = per-component weighted median of those normal components; replace flat cell vector if it improves or ties the cell's own SAD (flat cell: ties) and the segment has both components observed; edge cells of the segment get the fitted component along their edge (tangential part, which they cannot observe).
4. HUD/static guard: never move a cell whose zero-vector SAD is the min (stationary).
Cost estimate: one pass, ~R^2 loads per flat cell only; ~0.05-0.1 ms at b100.
Expected: head/torso/legs get (0,-41); arms (rotating) partially.
Risks: colour-similar ground/sky regions merging with the segment (grey avatar on grey ground), textured scenes unaffected (no flat cells), periodic studs (cells not flat at 13 px? stud luma range per 4 px cell may be < tau in fog).

## Questions
Is this the right mechanism and layer? Better alternative (e.g. colour-guided coherence weights instead of a new pass; foreground-preference in coherence medoid)? What will break?
