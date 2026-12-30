# Kromka Engine — development interface for ChatGPT and contributors

Use this guide before each change so features stay isolated and reviewable.

## Core rule

Implement the smallest isolated change that satisfies the requested game feature. Engine work belongs under engine/. Keep the live browser game in the repository root and the Railway deployment untouched unless the user explicitly asks to migrate it.

## Feature map

| Task | Main files |
| --- | --- |
| Island shape, coastline, terrain colors | src/world.rs, game-data/kromka.json |
| Tree and rock density, spread, scale | game-data/kromka.json |
| Ground maps and terrain material | src/world.rs, assets/textures/ |
| Sun, shadows, water | src/rendering.rs, game-data/kromka.json |
| Distance fog and editor camera | src/camera.rs, game-data/kromka.json |
| Player model, movement, jump/gravity, camera | src/player.rs, assets/models/player.glb |
| Tree/rock collision | src/world.rs (WorldObstacle), src/player.rs |
| Resource pickups and inventory HUD | src/interaction.rs |
| Native save/load slot | src/save.rs, src/main.rs |
| Survival stats and crafting recipes | src/survival.rs, src/interaction.rs |
| Placeable campfire kit | src/construction.rs |
| Grid building pieces (foundation/wall/door/window/roof) | src/construction.rs |
| Visual style preset and post-processing | src/config.rs, src/player.rs, src/environment.rs, src/world.rs |
| Deer animation and wildlife AI | src/creatures.rs, assets/models/roe-deer.glb |
| Wolf patrol/chase AI | src/creatures.rs, assets/models/wolf.glb |
| Player tuning | game-data/kromka.json |
| Weather and time of day | src/environment.rs, src/rendering.rs |
| Survival stats, crafting and recipes | extend src/interaction.rs or add src/survival.rs |
| Building placement and snapping | add src/construction.rs |
| Multiplayer client | add src/networking.rs |
| Resources | assets/models/, assets/textures/, assets/audio/ |
| Config shape and limits | game-data/kromka.schema.json |

## Data-driven changes

Prefer changing game-data/kromka.json for:
- island dimensions, terrain resolution, shore and hill profile, water level;
- tree and rock counts, placement radii and scale ranges;
- graphics profile, ambient and sun lighting, shadows, water roughness and fog;
- player walk speed, sprint speed, edge margin, jump speed and gravity.

The JSON structure is described by game-data/kromka.schema.json. Runtime validation runs at startup and safe built-in defaults are used if the config cannot be loaded or validated. Keep version at 1 unless an explicit config migration is implemented.

## Code boundaries

- main.rs wires plugins, resources and systems.
- config.rs loads, validates and applies quality profiles.
- camera.rs owns editor inspection-camera helpers.
- player.rs owns movement, jump/gravity, basic obstacle collision and third-person camera.
- interaction.rs owns local test pickups, respawn timers, inventory data and inventory HUD.
- survival.rs owns health/hunger/thirst decay, consumables, crafting recipes and survival HUD.
- construction.rs owns campfires, grid-snapped building parts, material costs and the construction HUD.
- rendering.style selects natural or the Sky-inspired preset; camera post-processing and atmospheric backdrop are in player.rs/environment.rs, while terrain and water palettes are in world.rs/rendering.rs.
- creatures.rs owns deer/wolf movement AI and deer animation graph setup.
- rendering.rs owns static light setup and water; environment.rs updates day/night lighting, fog, weather particles and the environment HUD.
- world.rs owns island geometry, terrain sampling, environment placement and simple obstacle components.
- New systems belong in separate files and should expose a small Plugin or startup/update systems.
- `save.rs` owns the versioned native save-slot format; keep browser storage as a separate backend rather than calling the native filesystem from WebAssembly.
- Keep game rules separate from visual code. Resource nodes should have gameplay components; rendering is only their visual representation.
- Avoid hard-coding tunable values across several modules. Add a config field when a value should be adjustable during iteration.

## Current prototype limits

- Player collision uses circles for tree trunks and rocks; it is not a full rigid-body or capsule solver.
- Jump/gravity follow the procedural height field. No stair solver, slope sliding, fall damage or ragdoll yet. Health/hunger/thirst are prototype meters with simple decay, not a tuned complete survival model.
- F collects one nearby test pickup. H eats berries, J drinks water, M uses a bandage, C crafts a bandage, and V crafts a campfire kit and B places a crafted campfire. Placed campfires are currently session-only and are not saved. Inventory is local to this runtime and is saved with player transform in the native desktop slot `saves/slot1.json` (F5/F9); browser persistence and multiplayer replication are not implemented.
- Deer uses a named Walk/Trot glTF animation clip when one is present. Wolf is currently static geometry/model with movement AI, not skeletal animation.
- Deer roam and flee when the player approaches. Wolf patrols and follows the player inside its alert radius. Combat and attacks are not implemented.
- The first construction pass supports foundations, solid walls, door openings, transparent window panes and two-piece roofs on a 4 m grid. Structures do not yet persist in saves and do not have full door interaction, stairs, furniture or room collision.
- The Sky-inspired visual preset uses broad visual traits (pastel colors, bright sky, bloom and soft cloud banks), not copied game assets. Volumetric fog is reserved for the high native profile and is not enabled on WebAssembly.
- Day/night and clear/rain/fog weather cycles are local runtime effects. Current time and weather are not yet included in save slots; rain uses lightweight mesh particles and has no audio yet.
- The new controller is not connected to the current authoritative multiplayer server.

## Validation

From the engine folder:

    cargo fmt
    cargo test
    cargo check
    cargo run --release

GitHub Actions runs Windows unit tests and compile checks. A successful build does not replace in-game testing of controls, models, GPU behavior and frame rate on the target computer.

## Browser target

The browser/WASM build must be tested separately. Do not route the live Railway game to the engine until assets, pointer/touch input, networking, save behavior and performance have been checked on real target browsers.

## Assistant workflow

For every requested improvement:
1. Read this guide and the affected module/config.
2. Make one focused patch in the smallest relevant module.
3. Add or update tests for deterministic logic and configuration validation.
4. Run the GitHub Actions tests and compile check.
5. Inspect the diff and clearly report what has and has not been tested in a real game session.

Never claim that a feature is playable merely because it compiles.
