8503:24856.120859100 wait output=2430 source=248561077443 captured=24856.107744300 alpha=1.000000 interval=0.006944767 deadline=24856.127743822 ready=24856.120919240 start=24856.120858200 result=Signaled expired=0
8504:24856.120862200 fg output=2430 source=248561077443 motion=false interpolated=false start=24856.120862100 interp_start=24856.120862100
8505:24856.127792300 present output=2430 source=248561077443 render_start=24856.120863400 flush_start=24856.120877000 pace_start=24856.121292900 start=24856.127744000 result=submitted
8507:24856.127829400 wait output=2431 source=248561216331 captured=24856.121633100 alpha=0.500000 interval=0.006944763 deadline=24856.134688586 ready=24856.132783536 start=24856.127828500 result=Signaled expired=0
8508:24856.127845200 fg output=2431 source=248561216331 motion=true interpolated=true start=24856.127831400 interp_start=24856.127842300
13637:24866.485038900 capture source=248664898901 captured=24866.489890100 previous=248664621119 superseded=1 depth=0 discontinuity=false gap=true eligible=false
13638:24866.485054000 wait output=3897 source=248664898901 captured=24866.489890100 alpha=1.000000 interval=0.014352020 deadline=24866.499318630 ready=24866.485115364 start=24866.485053100 result=Signaled expired=0
13639:24866.499413400 present output=3897 source=248664898901 render_start=24866.485056500 flush_start=24866.485070800 pace_start=24866.485198500 start=24866.499318800 result=submitted

codex
Yes, as a fixture submission check. The raw traces reproduce DXGI’s 119.83/141.90 FPS with the requested backend. One 30-second trial per case and no display ETW leave displayed pacing unverified. The older ~19 FPS DXGI result predates the documented repair and its ETW confirmation.
WGC had three gaps over 1.5× target across both runs. The 14.35 ms gap followed one of eight superseded captures at 71 FPS. Only that event disabled interpolation, and the trace shows the real frame was ready early with zero expired slots.
**Next fix:** Keep the 2× output cadence through an isolated WGC capture gap. Present the ready real frame on the next output slot while preserving the guard against interpolation across missing frames.

tokens used
62,705
Yes, as a fixture submission check. The raw traces reproduce DXGI’s 119.83/141.90 FPS with the requested backend. One 30-second trial per case and no display ETW leave displayed pacing unverified. The older ~19 FPS DXGI result predates the documented repair and its ETW confirmation.
WGC had three gaps over 1.5× target across both runs. The 14.35 ms gap followed one of eight superseded captures at 71 FPS. Only that event disabled interpolation, and the trace shows the real frame was ready early with zero expired slots.
**Next fix:** Keep the 2× output cadence through an isolated WGC capture gap. Present the ready real frame on the next output slot while preserving the guard against interpolation across missing frames.

