# Four seasons in Emberwatch

Replace the pier with an original overhead village. Show winter snow immediately
and let players change season without losing progress. Retain independent weather,
time, visibility comparison and the static Pages URL. Use Rust for collision,
beacon state, scene art and terrain lighting. Add two-axis browser controls,
record a seasonal preview, then test the route, clock, seasons, weather, shadows,
Wasm build and public delivery. No parent engine, schema or CDK changes.
Revert to cde2ca6 to restore the pier and its controls together.

## Audit

The runtime in engine/lib.rs owns movement, collision, seasonal scenery,
snow tracks, weather and sun and lantern visibility. docs/index.html and
docs/play.js expose season, time, weather and movement. preview.gif uses
the release Wasm. cargo test passed the route, ray and season tests.
Strict Clippy passed. An Edge pointer playthrough reached all three beacons
after changing seasons and weather. Snowfall is independent of snow cover.
The ice stays impassable and crossing requires the bridge. No engine tooling
or parent runbook changes were needed.

## Persistent ground cover

Replace the seasonal snow palette and looping airborne sprites with Rust
particles that deposit snow and litter. Keep cover between weather presets,
melt snow with warmth and rain, and let footprints disturb deposits. Show
the cycle in the live demo and README recording. Test deposition, persistence,
thaw and leaf decay alongside existing village checks. Restore f3a42c6 to
roll back code, assets and browser controls together.

## Ground cover audit

engine/cover.rs owns particle landing, local depth, thaw, leaf and petal
lifetimes and trampling. engine/lib.rs renders deposits and exports counters.
docs/play.js and docs/index.html run an interruptible 45-second cycle.
The release Wasm produced preview.gif. All five Rust tests and strict Clippy
passed. The local Edge route, manual presets, restart and mobile width passed.
Each flake represents a patch of snow. The river freeze remains seasonal,
and the snowman appears above a depth threshold. State lasts for the session.
No changes to native engine schemas, authoring tools or runbooks.

## Native HD lighting showcase

Use the actual Starforge Drift Rust wgpu backend with original winter art.
Capture matched control and lit frames in a local-only tool. Publish only
rendered media, a browser comparison and documentation. Preserve the playable
weather game, clearly identify its separate renderer and avoid distributing
unreleased code or assets. Validate the shadow, relief and bounce passes by
byte differences, inspect the final frames and test browser controls and Pages.
Roll back to 12e4ac0. No schema or authoring API changes.

## Native capture audit

The local Starforge Drift wgpu build rendered 480 images from original
generated art, with eight blockers, packed relief and one diffuse bounce.
Frame 30 changed 38,982 pixels with shadows, 137,669 with relief and
39,259 with bounce relative to each preceding pass before video encoding.
The private capture tool and art are excluded from the public repository.
The public comparison in docs/frost.js and docs/index.html uses one tiled
video in either WebM or MP4 to keep all four images synchronized.
Edge verified playback, four modes, seeking to frame 120, dragging the
divider, mobile width and launching docs/village.html. The local server
did not support byte range seeking, so playback uses a downloaded blob.
The previous playable game remains separate. No native runtime changes.

## Public CDK showcase

Use the real starforge-game wasm target with a new Python CDK scene and
public Frostlight art. Keep engine sources private. Validate both project
formats, test the browser runtime and publish only game code, data and
compiled runtime outputs. Keep Dreamworld captures local for review.

## CDK delivery audit

The Frostlight game replaces both the independent software renderer and
the comparison player. author/frostlight.py drives eight assets, lighting,
collision, solar time and weather. game/src/lib.rs plugs the quest, relief,
shadow casters and wisp into the actual Starforge browser loop. The final
scene uses a foreground mask to protect architectural detail during snowfall.
Both generated formats passed the CLI. See BUILD.md and verify.py for checks.
The browser uses WebGPU for the full feature set. Chromium can log that
Windows ignores powerPreference. The browser platform owner can remove this
note once Chromium honors the adapter hint. No engine source is distributed.

## Stock runtime migration

Frostlight now uses the authored host. The Python scene owns the landscape,
relief asset, shadow cylinders, bounce settings, follower and pickup choices
and diagnostic probe. The prior plugin and its bundle were removed from
the current tree. Both encodings validated. Edge verified pickup counts,
footprints and a weather loop. See BUILD.md. Restore afafeb2 as a unit to
roll back the scene and host together. Git transport is needed to publish
the compiled binary alongside the scene because the connector lacks a
binary upload operation.

## Python CDK walkthrough

Keep the same Frostlight scene, artwork, controls and stock host. Give the
engine and Python source priority on Pages. Add a CDK light animation and
show real source excerpts next to the canvas for solar lighting, shadows,
relief, seasons and pickup behavior. No game-specific runtime code. Validate
both project formats, confirm the compiled host stays identical and exercise
the source views, pickups and a season loop in Edge. Revert this change as
one unit to return to bfd17b0.

Implemented in author/frostlight.py and author/guide.py. Six source views
show the original Python and link to the exact GitHub lines. Compared the
scene with bfd17b0. Only the wisp light animation changed in project data.
The stock runtime and asset files are unchanged. Both formats passed CLI
validation. Local Edge WebGPU tests collected all three sparks, counted 16
footprints, verified thaw and observed leaves accumulate then recede as
snow returned. The GitHub connector cannot publish the binary protobuf
and recorded GIF together, so publish the commit through Git.

## Interactive season pass

Keep the same scene and gameplay. Use shared CDK weather responses for growing plants, puddles, heavy rain and lightning, thunder audio, settled leaves and particle kicks. Verify both formats and play a full loop before publishing. Roll back the public project and stock runtime together to b6d92f1.

The stock host implements the weather features. The Python scene supplies
sprite positions, phases, lightning times and the particle emitter.
Local WebGPU verification checked 100% snow cover, thaw to 100% wetness,
growth, rain, two lightning pulses, 9 leaf kicks and a return to snowfall.
Audio publication requires asset review. Git transport carries the binary
bundle, PNG sprites, protobuf and gameplay capture together.

## Scene music and thunder

Use the approved thunder from the prior review and render an approved
instrumental recipe through the Music Design editor model and shared CLI
renderer. Compare audio bytes before reusing its review. Bind one looping
scene cue and two delayed one-shots via Python. Keep the stock runtime
unchanged. Check both formats and playback events in Edge. Revert this
commit as a unit to restore 5da9895.

The Python scene now binds both sounds. The Music Design model and the
shared renderer reproduced the public Deep Theme WAV exactly. The owner
authorized the previously reviewed thunder clip. Both project formats
validated with 18 assets. The browser test observes media playback
and timing without providing any sound implementation to the game.
Git transport publishes the WAVs and protobuf together because the
connector has no binary upload operation.

## Interactive browser previews

Keep the same authored scene. Add an opt-in host control for seeking weather
and playing short, cancellable movement samples through standard input.
Author the preview list in Python. The host guide is separate from the
project encodings. Preserve pickup progress and avoid replaying skipped
audio. Test weather parity, invalid requests, controls, browser playback
and the normal loop. Revert the public bundle and private change together.
No matching open weather preview issue found. Board operations unavailable.

Implemented ten playable topics and five quick jumps with browser_preview
in author/guide.py. Verified all buttons, audio activation, guided collection,
keyboard takeover, leaf particles and retained progress in Edge. No game
project, art or audio changes. Use Git transport to publish the binary
runtime alongside its matching JavaScript loader. Roll back to 8eb67d3.
