# Emberwatch

**[Play in your browser ↗](https://infinite-wonder-llc.github.io/emberwatch/)** · No install · Keyboard, mouse or touch

[![Walk through winter snow, spring blossoms, summer greenery and autumn leaves](preview.gif)](https://infinite-wonder-llc.github.io/emberwatch/)

Carry a lantern through a top-down village and light three blue beacons. Follow the path to the western cottage, head south at the fork, then cross the wooden bridge to the east. Walk with **WASD**, **arrow keys**, or hold a point on the map to steer.

## Four seasons on the same trail

- **Winter** opens at 16:00 with falling snow. Look for footprints, snowy roofs, a frozen river and the snowman east of the bridge.
- **Spring** brings pink blossoms and drifting petals.
- **Summer** fills the banks with green foliage and yellow wildflowers.
- **Autumn** turns the canopy orange and scatters leaves over the path.

Change season without losing your lights. Each season starts with its own default weather. Choose clear skies, rain, storm, snow or fog to experiment. Storm mode includes brief flashes.

## Watch the shadows move

Drag the clock from morning to late afternoon. Watch the pines cast longer shadows across the trail, then toggle **Ray shadows** to compare. At night, walk past a tree with your lantern. The clock pauses when dragged and runs a full day in four minutes.

This standalone Rust and WebAssembly game explores lighting ideas from Starforge Drift with original procedural art inspired by Dreamworld. Its software renderer traces sunlight and local light toward the source through a height map of trees and cottages. It uses direct visibility rays. Window halos and weather are drawn separately. The native engine and its assets remain separate.

## Build locally

Use stable Rust and a static HTTP server. The checked-in WebAssembly file lets GitHub Pages serve the game directly from docs.

```sh
rustup target add wasm32-unknown-unknown
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/emberwatch.wasm docs/
python -m http.server 8000 --directory docs
```

Open [localhost](http://localhost:8000). The simulation and rendering live in [engine/lib.rs](engine/lib.rs). Browser input and presentation live in [docs/play.js](docs/play.js).
