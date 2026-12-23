# Emberwatch

**[Play in your browser ↗](https://infinite-wonder-llc.github.io/emberwatch/)** · No install · Keyboard, mouse or touch

[![A keeper lights three beacons as sunset turns to rain, lightning and snow](preview.gif)](https://infinite-wonder-llc.github.io/emberwatch/)

Carry your lantern to the three blue sparks to guide travelers across the lake. Walk with **A / D**, the **arrow keys**, or hold a spot on the pier. There is no time limit.

## Try these three shots

- **Golden hour** · Drag the clock to 17:30. Watch the shadows stretch along the planks. Scrubbing freezes the sky. Run the clock to see a full day in four minutes.
- **Midnight fog** · Stand beside a short post and toggle **Ray shadows**. Watch the wedge of darkness move through the lantern glow as you cross the post.
- **Storm over the lake** · Switch from rain to storm for wind and lightning, then snow for a white dusting on the pier. Storm mode includes brief flashes.

## How the light works

This standalone Rust and WebAssembly study explores a lighting technique from Starforge Drift. It uses its own small software renderer and original procedural art. The native engine is separate.

Each lit sample on the pier and in the mist traces a 2D line toward a light. The renderer checks the ray height where it crosses each post. A post blocks the light when the ray passes below its top. The sun angle follows the clock. The lantern travels with the keeper and each beacon becomes a fixed light once lit.

The lake samples the reflected skyline with animated offsets. The lighthouse beam and halos are painted effects. The demo uses direct visibility rays, with no hardware ray tracing or indirect bounce pass.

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
