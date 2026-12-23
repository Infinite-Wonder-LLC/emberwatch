# Emberwatch

**[Play in your browser ↗](https://infinite-wonder-llc.github.io/emberwatch/)** · No install · Keyboard, mouse or touch

[![Watch snow stick and melt, autumn leaves settle, and rain wash the trail](preview.gif)](https://infinite-wonder-llc.github.io/emberwatch/)

Carry a lantern through a top-down village and light three blue beacons. Follow the path to the western cottage, head south at the fork, then cross the wooden bridge to the east. Walk with **WASD**, **arrow keys**, or hold a point on the map to steer.

## Watch the ground change

**Auto seasons** starts at 13:00 and loops through 45 seconds of weather. Watch the red tiles on the western cottage disappear under snow, then reappear in patches. Follow the trail through spring petals and summer greenery. Autumn leaves settle on the paths and bridge until rain washes them away.

- **Snow** deposits powder on the ground, bridge, trees and rooftops. Walk to press tracks into the snow. The snow percentage measures mean depth across the map.
- **Clear** stops new snowfall. Set the clock to midnight in winter to preserve the snow, or noon to melt it. Rain accelerates the thaw.
- **Autumn** drops amber and red leaves. Switch to summer to stop new leaves falling. The counter includes settled leaves and petals, even those buried under snow. Walk across them or choose rain to clear them faster.

Selecting a season, weather or time takes manual control. Press **Auto seasons** to resume the sequence. Pausing the clock holds the sun in place while particles keep moving. Restart clears the ground and the three beacons. Storm mode includes brief flashes.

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
