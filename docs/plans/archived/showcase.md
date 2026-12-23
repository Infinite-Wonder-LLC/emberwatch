# Emberwatch

Build a standalone public Rust browser game demonstrating the Starfall Vale
height visibility idea with original art. Keep all private source and assets
outside this repository. Implement a moving lantern and beacon objective,
time-dependent light, weather, and a direct comparison. Ship a static Pages
build and capture the running scene. Verify native tests, strict Clippy,
Wasm build, controls and public delivery. Roll back by reverting the site
commit or unpublishing Pages. No engine schema or CDK changes are involved.

## Implementation audit

The Rust runtime in engine/lib.rs and the browser controls in docs/play.js
implement the three-beacon walk, five weather modes, simulated clock and
direct visibility toggle. The shipped docs/emberwatch.wasm generated the
README animation. Native tests passed for all weather presets, shadow angles
and beacon completion. Strict Clippy passed. Edge completed and restarted the
game locally. The demo has no native renderer dependency or private assets.
No release of the parent engine or changes to its tooling are required.

The public Pages build passed an Edge keyboard playthrough and restart.
A 390 px emulated touch viewport verified walking to a beacon, scrubbing
the clock, selecting fog and fitting the controls without horizontal scroll.
GitHub CLI configured the repository and Pages because those operations
were unavailable in the connector. Git pushed the initial binary build
because the connector commit operation requires an existing parent.
