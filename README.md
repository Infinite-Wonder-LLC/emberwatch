# Frostlight

**[Play Frostlight on GitHub Pages](https://infinite-wonder-llc.github.io/emberwatch/)** · [Python CDK scene](author/frostlight.py) · [Rust game plugin](game/src/lib.rs)

[![A keeper crosses the apothecary trail through snow, thaw, rain and autumn leaves](preview.gif)](https://infinite-wonder-llc.github.io/emberwatch/)

Walk with **WASD** or **arrow keys**. Rescue the three sparks near the western lamp, the bend in the path and the eastern lantern. Each rescued spark circles the keeper. Watch the blue wisp pass behind a rock as the sun sets.

Use a desktop browser with WebGPU for the full effects. The page identifies the graphics backend. Canvas 2D has reduced lighting and weather support. The animation above is an accelerated recording of the game.

## What runs where

| Layer | Responsibility |
| --- | --- |
| [Python CDK](author/frostlight.py) | Defines the camera, scene, player, collision walls, lights, weather, vegetation and 64-second solar cycle. Produces [JSON](docs/project.json) and [protobuf](docs/project.pb). |
| [Rust game plugin](game/src/lib.rs) | Connects the landscape, packed relief texture and eight shadow casters. Requests a diffuse bounce, moves the wisp, handles spark collection and reports engine readings. |
| Starforge Drift | Runs the scene, input, collision, fixed steps, solar lighting, lamp gain, precipitation, snowpack, footprints, wetness, vegetation levels and renderer. |
| [Browser page](docs/index.html) | Loads the compiled game and shows live Rust readings and the CDK excerpt. Python runs at build time. |

The browser loads the JSON. Watch for the Starforge renderer message in the browser console. The game calls the engine’s browser entry point directly. The simulation and rendering run in the compiled WebAssembly module. The earlier standalone renderer and video comparison have been retired.

## One minute on the trail

| Seconds | What to watch |
| --- | --- |
| 0–12 | Snow builds. Walk to leave footprints and watch fresh snow fill them. |
| 12–17 | Snow stays on the ground as the lamps come on. |
| 17–27 | The snowpack thaws into water. Tracks disappear. |
| 27–36 | Pink ground flowers appear as water drains. |
| 36–46 | Rain wets the path again. |
| 46–64 | Two authored leaf layers accumulate, hold and recede during the next snowfall. |

The background has painted snow on the trees and roof. The additional snow on the trail is dynamic. The leaf reading measures simulated layer coverage, not a count of individual particles. This is an authored local forecast, with thaw scheduled separately from sunlight.

## Build and verify

The engine and SDK sources are private. Anyone can play the checked-in browser build. Rebuilding requires an authorized checkout of Starforge Drift at revision `558cddc970e43627a8e0a5235c255b9233fcca55` in a sibling directory called `starforge-drift-main`, Python 3.11 with the SDK dependencies, Rust with the wasm32-unknown-unknown target and wasm-pack.

From the demo repository in PowerShell, run the following commands with the Starforge CLI on PATH.

```powershell
$env:PYTHONPATH = (Resolve-Path ../starforge-drift-main/sdk-python).Path
uv run --python 3.11 --with "protobuf>=7.35.1" python author/frostlight.py
starforge validate docs/project.json
starforge validate docs/project.pb
wasm-pack build game --target web --out-dir ../target/web --no-opt
Copy-Item target/web/frostlight.js,target/web/frostlight_bg.wasm docs/
uv run python -m http.server 8000 --directory docs
```

Open [localhost](http://localhost:8000). The [build record](BUILD.md) identifies the engine revision, runtime hashes and browser checks. The Frostlight backdrop was generated with OpenAI image generation. The project adds a surface map, foreground mask, keeper sprite, spark and seasonal layers. No Dreamworld assets are distributed.
