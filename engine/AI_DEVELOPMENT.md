# Kromka Engine — development interface for ChatGPT and contributors

This guide is the working map for extending this engine. Use it before each change so features stay isolated and reviewable.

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
| Player model, movement and follow camera | src/player.rs, assets/models/player.glb |
| Player movement speeds and edge margin | game-data/kromka.json |
| Weather and time of day (next module) | add src/weather.rs |
| Survival stats and interaction (next modules) | add src/survival.rs and src/interaction.rs |
| Creatures and AI (next module) | add src/creatures.rs |
| Construction and snapping (next module) | add src/construction.rs |
| Multiplayer client (next module) | add src/networking.rs |
| Tree, rock, texture and audio resources | assets/models/, assets/textures/, assets/audio/ |
| Config shape and limits | game-data/kromka.schema.json |

## Data-driven changes

Prefer changing game-data/kromka.json for world and tuning values:
- island dimensions, terrain resolution, shore and hill profile, water level;
- tree and rock counts, placement radii and scale ranges;
- graphics profile, ambient and sun lighting, shadows, water roughness and fog;
- player walk speed, sprint speed and island-edge margin.

The JSON structure is described by game-data/kromka.schema.json. Runtime validation runs at startup and safe built-in defaults are used if the config cannot be loaded or validated. Keep version at 1 unless an explicit config migration is implemented.

## Code boundaries

- main.rs only wires plugins, resources and systems.
- config.rs loads, validates and applies quality profiles.
- camera.rs owns editor inspection-camera helpers.
- player.rs owns the current prototype player movement and third-person follow camera.
- rendering.rs owns common lighting and water rendering.
- world.rs owns island geometry, terrain sampling, and environment placement.
- New systems belong in separate files and should expose a small Plugin or startup/update systems.
- Keep game rules separate from visual code. Resource nodes should have gameplay components; rendering is only their visual representation.
- Avoid hard-coding tuning values across several modules. Add a config field when a value should be adjusted during iteration.

## Current gameplay prototype limits

The current player is only a movement/camera prototype:
- WASD or Up/Down moves; Q/E turns; Shift sprints.
- If assets/models/player.glb exists it is loaded; otherwise a capsule is shown.
- Ground height follows the procedural terrain function.
- Collision with trees, rocks, walls and buildings, slopes, jump/gravity, interaction, survival stats and animation are not implemented yet.
- The new controller is not connected to the existing authoritative multiplayer server.

Trees and rocks load optional GLB files from assets/models/. Ground base-color and normal maps are loaded from assets/textures/ when present. Missing files fall back to the procedural scene; this is intentional.

## Validation

From the engine folder:

    cargo test
    cargo check
    cargo run --release

From the repository root:

    cargo test --manifest-path engine/Cargo.toml
    cargo check --manifest-path engine/Cargo.toml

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
