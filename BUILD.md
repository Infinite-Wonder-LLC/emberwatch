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

Both files passed Rust CLI validation with one scene and eighteen assets.
Edge selected WebGPU. Keyboard checks collected all three sparks, left
16 footprints, observed snow melt into water and saw leaf coverage build
and recede. The storm has two visual lightning pulses. The weather clock triggers two delayed thunder cues. Nine leaf contacts triggered bursts in a test walk. The README preview records the stock WebGPU canvas. The source viewer reads functions extracted by author/guide.py. The browser only selects and highlights those excerpts.
The public bundle contains compiled WebAssembly and embedded shaders.
Engine and CDK sources remain private. Hashes identify the deployed
files. Independent compilation requires private checkout access.

Run `uv run --with playwright python verify.py https://infinite-wonder-llc.github.io/emberwatch/`
on Windows with Edge and WebGPU. Expect just over one simulation minute.

## Audio

The Music Design editor model rebuilt the existing public Deep Theme
recipe. Starforge’s CLI used the editor’s shared Rust renderer to export
the WAV. Its SHA-256 matches the approved 12-second recording. Music
loops at 0.62 gain. The original 4.8-second thunder recording was generated
with OpenAI Sound and approved for this demo. Its cue uses 0.95 gain.
Python binds both through the stock runtime. A click on the game or a
movement key unlocks browser audio. The animated README preview is silent.

## SHA-256

- `docs/starforge_game_bg.wasm`  `edf5e3af6d97ea7fbeda7e18de7e198772bcc9b04101b2f071adf4036130218c`
- `docs/starforge_game.js`  `63cf03bef2fa2cc1707ae2cd62ef799d00ef9b45b0e084d763815358801f86ca`
- `docs/project.json`  `93d8084e9ed1cc05362822552645a9e9a0b8264629ef64873620bb006a66f88f`
- `docs/project.pb`  `43e3d1eabcdb9ae20c918f9a09a880adfcc201c250eed790af5469cadac51a1c`
- `author/frostlight.py`  `7d07bfc88e505c40e3f58584df67e04525ad0e360561fb099a030e22eaea091c`
- `docs/guide.json`  `e2500d62411e2590718b8fd5296d9ec86a4fcf8012d05f8612d9a3de22d5903b`
- `author/deep_theme.sfmusic.json`  `e0ec4bee58b9dc135c9075a5750f9723002aaabe538120928300a1315acc19a4`
- `docs/assets/deep_theme.wav`  `5d3da31331651ca9c753db1c36d5d62a5d410f1b3400337149a56b0ad3392841`
- `docs/assets/thunder.wav`  `ee690859b781dba1ee1bddc2a9a87ba1d9c3f9ef7f60c7edc1fef4e4fe040091`
