# Four seasons in Emberwatch

Replace the pier with an original overhead village. Show winter snow immediately
and let players change season without losing progress. Retain independent weather,
time, visibility comparison and the static Pages URL. Use Rust for collision,
beacon state, scene art and terrain lighting. Add two-axis browser controls,
record a seasonal preview, then test the route, clock, seasons, weather, shadows,
Wasm build and public delivery. No parent engine, schema or CDK changes.
Revert to cde2ca6 to restore the pier and its controls together.

## Audit

The runtime in engine/lib.rs owns movement, collision, seasonal scenery,
snow tracks, weather and sun and lantern visibility. docs/index.html and
docs/play.js expose season, time, weather and movement. preview.gif uses
the release Wasm. cargo test passed the route, ray and season tests.
Strict Clippy passed. An Edge pointer playthrough reached all three beacons
after changing seasons and weather. Snowfall is independent of snow cover.
The ice stays impassable and crossing requires the bridge. No engine tooling
or parent runbook changes were needed.

## Persistent ground cover

Replace the seasonal snow palette and looping airborne sprites with Rust
particles that deposit snow and litter. Keep cover between weather presets,
melt snow with warmth and rain, and let footprints disturb deposits. Show
the cycle in the live demo and README recording. Test deposition, persistence,
thaw and leaf decay alongside existing village checks. Restore f3a42c6 to
roll back code, assets and browser controls together.

## Ground cover audit

engine/cover.rs owns particle landing, local depth, thaw, leaf and petal
lifetimes and trampling. engine/lib.rs renders deposits and exports counters.
docs/play.js and docs/index.html run an interruptible 45-second cycle.
The release Wasm produced preview.gif. All five Rust tests and strict Clippy
passed. The local Edge route, manual presets, restart and mobile width passed.
Each flake represents a patch of snow. The river freeze remains seasonal,
and the snowman appears above a depth threshold. State lasts for the session.
No changes to native engine schemas, authoring tools or runbooks.
