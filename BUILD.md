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
and recede. The README preview is from the earlier plugin-based build.
The public bundle contains compiled WebAssembly and embedded shaders.
Engine and CDK sources remain private. Hashes identify the deployed
files. Independent compilation requires private checkout access.

Run `uv run --with playwright python verify.py https://infinite-wonder-llc.github.io/emberwatch/`
on Windows with Edge and WebGPU. Expect just over one simulation minute.

## SHA-256

- `docs/starforge_game_bg.wasm`  `24e17cec2311635d23fce4c56c78c12d008e2789046455d46bf9298b1956fbfe`
- `docs/starforge_game.js`  `3ea4e0103dbdeb34211e506800a03a058a47e99a7eb43fa43fb64925495a6174`
- `docs/project.json`  `be13c891a2a4a93428f14a203d6c1269639d282f7b980767fe47ec2ec4f96ef0`
- `docs/project.pb`  `f407ad2dbe3e153139bf25ba48386ca698142f5c3fc38d073d44dc0c2cc6af54`
- `author/frostlight.py`  `f1e91324b86bb8095ee7c75e7b2c3e3158c53bd6db27a4f03e5e0d065c84eadd`
