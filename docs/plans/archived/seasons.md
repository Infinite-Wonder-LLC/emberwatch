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
