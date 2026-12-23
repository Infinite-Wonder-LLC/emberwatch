# Browser build record

Frostlight links the private Starforge Drift crates at commit
`558cddc970e43627a8e0a5235c255b9233fcca55`. The public Rust plugin calls
`starforge_engine::platform::start_browser_game`. The browser displays
readings from the engine’s `ground_at`, `tracks`, `vegetation` and
`sunlight` APIs. The engine is distributed in compiled form. WebAssembly
and its embedded shader data are downloadable by anyone who opens the site.

The Python CDK synthesized both scene formats. The Rust CLI validated
one scene and eight assets in each. Edge selected the wgpu BrowserWebGpu
backend. A keyboard playthrough collected all three sparks, left 16
footprints and reached 100% leaf cover after thaw and rain. The README
recording uses screenshots of that playthrough.

Run `uv run --with playwright python verify.py https://infinite-wonder-llc.github.io/emberwatch/`
on Windows with Edge and WebGPU to check live weather transitions, movement,
footprints and the embedded CDK excerpt. The test takes about one simulation minute.

The hashes below identify this deployment. They allow a downloaded file to
be checked against the release record. Reproducing the build independently
requires access to the private dependencies.

## SHA-256

- `docs/frostlight_bg.wasm`  `deb4c6436bbb98aa0760961fd594eac19507fb72a3a9c60d9810e278f924a9b9`
- `docs/frostlight.js`  `12ada7c6dcfe407175f8b5f26a43537e1d7c5bacd1265b4b67928b90df89076a`
- `docs/project.json`  `789796be26b5b9d1cc4f468df4e1799f832bc12ea5d9e8c9d5917c8b30e5d2e6`
- `docs/project.pb`  `4635b3f2b4fb62f4045a0f8e356d83484830dcb3614fdd707d0faa1b42e99b4a`
- `author/frostlight.py`  `168388849c26622bfd43a74024e492fd3feb7fab6d34e4f73bf18aa231dd50cc`
- `game/src/lib.rs`  `8e862a6ef43ea8d52f8ec4f8287411afafd9879ace27b31a3212348df701b48c`
