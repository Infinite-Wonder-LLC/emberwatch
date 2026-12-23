# Starforge Drift · Python CDK

**Frostlight** is a playable lighting and seasons showcase. Python builds the scene. The stock Starforge Drift engine runs it without a game-specific Rust plugin.

**[Play Frostlight on GitHub Pages](https://infinite-wonder-llc.github.io/emberwatch/)** · [Python CDK scene](author/frostlight.py) · [Engine build](BUILD.md)

[![The apothecary trail cycles through snow, thaw, rain and autumn leaves](preview.gif)](https://infinite-wonder-llc.github.io/emberwatch/)

Click the game or press a movement key to enable sound. Walk with **WASD** or **arrow keys**. Rescue the three sparks near the western lamp, the bend in the path and the eastern lantern. Each rescued spark circles the keeper. Stay through autumn, then walk through orange piles on the path. Leaves lift, scatter and land in new positions. The storm includes two brief lightning flashes.

Use a desktop browser with WebGPU for the full effects. The page identifies the graphics backend. Canvas 2D has reduced lighting and weather support. The animation above shows a full cycle recorded from the WebGPU canvas at about 5× speed.

## Explore the Python as you play

Choose a moment below the canvas or click a topic beside the game. **Storm** jumps to a downpour just before lightning. **Leaf kicks** walks the keeper through a pile. **Pickups** demonstrates the route to all three sparks.

Each choice jumps the live weather clock and shows the matching Python function. Guided walks begin at the trail entrance. Use WASD or the arrow keys to take over. Weather jumps clear old tracks and displaced leaves. Collected sparks stay with you until you restart.

[The Python guide](author/guide.py) sets the timing and directions through the CDK. The engine performs the movement, collisions, pickups and weather simulation.

| Topic | What to watch |
| --- | --- |
| [Seasons](author/frostlight.py#L263) | Footprints, fresh snow, thaw, spring flowers, rain and persistent leaf cover |
| [Sun & lamps](author/frostlight.py#L39) | Seven lamps responding to a 64-second day |
| [Wisp](author/frostlight.py#L71) | An orbiting blue light that pulses every 3.2 seconds |
| [Shadows](author/frostlight.py#L96) | Ray-traced shadows from eight cylinders and indirect bounce light |
| [Relief & water](author/frostlight.py#L22) | The ground relief map and water glints |
| [Pickups](author/frostlight.py#L124) | Contact-triggered orbits and live diagnostic readings |
| [Growth](author/frostlight.py#L149) | Staggered growth and wind across flower beds |
| [Storm](author/frostlight.py#L228) | Six wet areas and a foreground curtain of rain |
| [Leaf kicks](author/frostlight.py#L182) | Settled leaves and contact-triggered particle bursts |
| [Music & thunder](author/frostlight.py#L309) | A looping theme and two thunderclaps triggered by the weather clock |

## Music Design

Open [Deep Theme](author/deep_theme.sfmusic.json) in Starforge’s Music Design editor to inspect the 80 BPM instrumental. The CDK loops the [12-second recording](docs/assets/deep_theme.wav) on the music bus. Each lightning flash schedules [thunder](docs/assets/thunder.wav) 0.85 seconds later on the weather bus. The two sounds have independent levels.

## What runs where

| Layer | Responsibility |
| --- | --- |
| [Python CDK](author/frostlight.py) | Defines the map, player, lights, relief, shadow cylinders, bounce, orbits, pickup distances, probe and seasonal forecast. Produces [JSON](docs/project.json) and [protobuf](docs/project.pb). |
| Starforge Drift | Loads the scene, handles input and collisions, moves lights, collects sparks, simulates sunlight, precipitation, snowpack, footprints, wetness and vegetation, and renders the frame. |
| [Browser page](docs/index.html) | Starts the stock WebAssembly runtime with the authored host, displays engine readings and shows a Python excerpt. |

## How a spark works

Each spark starts at a landmark. This line in the Python scene tells the engine when to start its orbit.

```python
scene.attach_orbit(f"ember{i}", target="keeper", radii=(0.66, 0.4), speed=2,
                   phase=i * tau / 3, pickup_radius=0.9)
```

The first time the keeper walks within 0.9 world units, the spark joins the orbit. The three phases space them evenly. The blue wisp has no pickup radius, so it follows immediately. The engine samples the keeper with `attach_diagnostics` and reports the number collected through the `starforge-diagnostics` browser event.

Python runs at build time. The browser loads the JSON and stock Starforge runtime. There is no game-specific Rust crate. See [the build record](BUILD.md) to verify the files.

## One minute on the trail

| Seconds | What to watch |
| --- | --- |
| 0–12 | Snow builds. Walk to leave footprints and watch fresh snow fill them. |
| 12–17 | Snow stays on the ground as the lamps come on. |
| 17–27 | Melting snow feeds six puddles. Tracks disappear. |
| 27–36 | 54 flowers grow from their roots in nine beds as the puddles shrink. |
| 36–46 | Heavy rain refills puddles. Two flashes are each followed by thunder. |
| 46–64 | 108 leaves drift down over two ground layers. Walk across a pile to kick up particles before the next snowfall. |

The background has painted snow on the trees and roof. The additional snow on the trail is dynamic. The leaf percentage tracks seasonal coverage. The kick counter records foot contacts that move settled leaves. This is an authored local forecast, with thaw scheduled separately from sunlight.

## Build and verify

The engine and SDK sources are private. Anyone can play the checked-in browser build. Rebuilding requires an authorized checkout of Starforge Drift at revision `cf425a8ae31944c17dcb750c1ef5a62f8a28fc7d` in a sibling directory called `starforge-drift-main`, Python 3.11 with the SDK dependencies, Rust with the wasm32-unknown-unknown target and wasm-pack.

From the demo repository in PowerShell, run the following commands with the Starforge CLI on PATH.

```powershell
# Optional when editing music. Render to a new directory for review.
starforge audio render --recipe author/deep_theme.sfmusic.json --out target/music-review
$env:PYTHONPATH = (Resolve-Path ../starforge-drift-main/sdk-python).Path
uv run --python 3.11 --with "protobuf>=7.35.1" python author/frostlight.py
uv run --python 3.11 --with "protobuf>=7.35.1" python author/guide.py
starforge validate docs/project.json
starforge validate docs/project.pb
$env:CARGO_PROFILE_RELEASE_LTO = "off"
$env:CARGO_PROFILE_RELEASE_OPT_LEVEL = "2"
$env:CARGO_PROFILE_RELEASE_STRIP = "symbols"
$env:RUSTFLAGS = "--remap-path-prefix=$HOME=/builder"
wasm-pack build ../starforge-drift-main/runtime-rust/game --target web --out-dir "$PWD/target/web" --no-opt --no-default-features --features wasm
Copy-Item target/web/starforge_game.js,target/web/starforge_game_bg.wasm docs/
uv run python -m http.server 8000 --directory docs
```

Open [localhost](http://localhost:8000). Changes to the scene only require the two Python scripts and validation. Reuse the checked-in WebAssembly files unless the engine changes. The [build record](BUILD.md) identifies the engine revision, runtime hashes and browser checks. The Frostlight backdrop was generated with OpenAI image generation. The project adds a surface map, foreground mask, keeper sprite, spark and seasonal layers. No Dreamworld assets are distributed.
