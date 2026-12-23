# Frostlight · Starforge Drift

**[Explore the native lighting passes ↗](https://infinite-wonder-llc.github.io/emberwatch/)**  ·  [Play the seasonal village](https://infinite-wonder-llc.github.io/emberwatch/village.html)

[![A wisp lights the snowy apothecary trail and rippling pond](vale.gif)](https://infinite-wonder-llc.github.io/emberwatch/)

Pause as the blue wisp reaches the rocks along the shore. Choose a pass and drag across the scene. Both sides show the same instant, down to the falling snowflakes.

## How Frostlight works

The native Starforge Drift Rust renderer captured 120 views of each lighting pass through wgpu. The browser plays synchronized footage at 15 frames per second. The playback rate describes the recording only. The engine source stays private.

| Comparison | What to look for |
| --- | --- |
| Full lighting | Compare the radial light with all three effects combined. Watch the reflections under the dock. |
| Shadows | Eight cylindrical proxies at boulders and posts block the wisp. Five visibility samples soften the edges. |
| Sprite relief | A packed surface map supplies normals, gloss and height. Look for highlights moving across the cobbles. |
| Color bounce | A single indirect pass gathers light from raised texels in 24 directions. Look for subtle fill near the bank. |

The winter background was generated with OpenAI image generation. The illustration includes painted highlights and shadows. The moving light, visibility, relief, color bounce, drifting shade, pond ripples and snow sprites were rendered in Starforge Drift. All four passes share the same illustration and ambient cycle. The two video formats contain the same four synchronized views. Compression can soften small differences.

## Emberwatch · Playable weather game

**[Walk the village ↗](https://infinite-wonder-llc.github.io/emberwatch/village.html)** · Keyboard, mouse or touch

[![Watch snow stick and melt, autumn leaves settle, and rain wash the trail](preview.gif)](https://infinite-wonder-llc.github.io/emberwatch/village.html)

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

## Build the weather game locally

Use stable Rust and a static HTTP server. The checked-in WebAssembly file lets GitHub Pages serve the game directly from docs.

```sh
rustup target add wasm32-unknown-unknown
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/emberwatch.wasm docs/
python -m http.server 8000 --directory docs
```

Open [the village](http://localhost:8000/village.html). The root page plays the pre-rendered Frostlight comparison. The simulation and rendering live in [engine/lib.rs](engine/lib.rs). Browser input and presentation live in [docs/play.js](docs/play.js).
