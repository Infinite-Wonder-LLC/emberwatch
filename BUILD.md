# Browser build record

Frostlight runs the stock Starforge Drift browser host at private revision
`36701172a2452a5f3f79c33104c060f4c540a073`. The page selects `authored`. The engine
build takes no Frostlight code as input. The simulation reads the generated
project JSON. The matching protobuf file is available for inspection.

Open browser developer tools and run this snippet to see a live sample
directly from the engine.

```js
window.addEventListener("starforge-diagnostics", e => console.table(JSON.parse(e.detail)), {once:true})
```

The probe samples local ground conditions at the keeper. Tracks and leaves
are scene totals. The collection count excludes the permanent companion.

Both files passed Rust CLI validation with one scene and eight assets.
Edge selected WebGPU. Keyboard checks collected all three sparks, left
16 footprints, observed snow melt into water and saw leaf coverage build
and recede. The README preview records the stock WebGPU canvas. The source viewer reads functions extracted by author/guide.py. The browser only selects and highlights those excerpts.
The public bundle contains compiled WebAssembly and embedded shaders.
Engine and CDK sources remain private. Hashes identify the deployed
files. Independent compilation requires private checkout access.

Run `uv run --with playwright python verify.py https://infinite-wonder-llc.github.io/emberwatch/`
on Windows with Edge and WebGPU. Expect just over one simulation minute.

## SHA-256

- `docs/starforge_game_bg.wasm`  `24e17cec2311635d23fce4c56c78c12d008e2789046455d46bf9298b1956fbfe`
- `docs/starforge_game.js`  `3ea4e0103dbdeb34211e506800a03a058a47e99a7eb43fa43fb64925495a6174`
- `docs/project.json`  `45d2a98eb400e4ec9afc0b00802e33a254ca21455af4e69aee08e91c58f77920`
- `docs/project.pb`  `374898d4825f56f97ed38ccf9dc47f0a19ae7c7ccfe475696486e6e71b2ab342`
- `author/frostlight.py`  `4e38aae57308ace132a3ec1783c68264c2d04326a1b4895fc32c18c8e2631330`
- `docs/guide.json`  `6344d4e2feefc40297914e6f8fe7bb05984991f8a2035989e401b4f27e253cb2`
