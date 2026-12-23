# Browser build record

Frostlight runs the stock Starforge Drift browser host at private revision
`33f7e73af82e40a7f2269abeab9b8d735e275ef8`. The page selects `authored`. The engine
build takes no Frostlight code as input. The simulation reads the generated
project JSON. The matching protobuf file is available for inspection.

Open browser developer tools and run this snippet to see a live sample
directly from the engine.

```js
window.addEventListener("starforge-diagnostics", e => console.table(JSON.parse(e.detail)), {once:true})
```

The probe samples local ground conditions at the keeper. Tracks and leaves
are scene totals. The collection count excludes the permanent companion.

Both files passed Rust CLI validation with one scene and sixteen assets.
Edge selected WebGPU. Keyboard checks collected all three sparks, left
16 footprints, observed snow melt into water and saw leaf coverage build
and recede. The storm has two visual lightning pulses. The public scene has no audio binding while the original thunder sample awaits review. Nine leaf contacts triggered bursts in a test walk. The README preview records the stock WebGPU canvas. The source viewer reads functions extracted by author/guide.py. The browser only selects and highlights those excerpts.
The public bundle contains compiled WebAssembly and embedded shaders.
Engine and CDK sources remain private. Hashes identify the deployed
files. Independent compilation requires private checkout access.

Run `uv run --with playwright python verify.py https://infinite-wonder-llc.github.io/emberwatch/`
on Windows with Edge and WebGPU. Expect just over one simulation minute.

## SHA-256

- `docs/starforge_game_bg.wasm`  `edf5e3af6d97ea7fbeda7e18de7e198772bcc9b04101b2f071adf4036130218c`
- `docs/starforge_game.js`  `63cf03bef2fa2cc1707ae2cd62ef799d00ef9b45b0e084d763815358801f86ca`
- `docs/project.json`  `f3acdfbd369e75415a29967f21250e9fd1184867caaac5414b574d51c0318bd2`
- `docs/project.pb`  `8c028043e000f869a7db8173fc1f98ab3b9817b635f36b69a93f9539d3bb70f0`
- `author/frostlight.py`  `ad223f20fc41239b8dd17e5aa659e7189a11580ccf58316d6d119f1fa8f6661e`
- `docs/guide.json`  `fbd4b009237b9198be7a4d8b325917017e62925b84ab61872bbf592df4f43336`
