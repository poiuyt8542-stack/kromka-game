# Kromka Engine — development interface for ChatGPT and contributors

This file defines how to extend Kromka without turning the runtime into one huge source file.

## Core rule

Make the smallest isolated change that implements the requested game feature. Keep the old browser build in the repository root untouched unless a task explicitly asks to change it. Engine work belongs under engine/.

## Where to change things

| Task | Main files |
| --- | --- |
| Island shape, coastline, terrain, terrain colors | src/world.rs, values in game-data/kromka.json |
| Tree and rock density, spawn radius and scale | game-data/kromka.json |
| Sun, shadows, water appearance | src/rendering.rs, game-data/kromka.json |
| Camera and editor navigation | src/camera.rs |
| Weather and time of day (future module) | add src/weather.rs, register it in src/main.rs |
| Player movement and interaction (future module) | add src/player.rs |
| Creatures and AI (future module) | add src/creatures.rs |
| Building placement and snapping (future module) | add src/construction.rs |
| Multiplayer client (future module) | add src/networking.rs |
| Models, textures, audio | assets/models/, assets/textures/, assets/audio/ |
| Platform/build settings | Cargo.toml, .github/workflows/ |

## Data-driven changes

Prefer changing game-data/kromka.json for:
- island scale and terrain density;
- shoreline, hill height and water level;
- number and spread of trees and rocks;
- sun strength, shadow toggle, water roughness and fog distance.

The JSON structure is described by game-data/kromka.schema.json. Runtime validation runs on startup and safe defaults are used if the file is invalid. Keep the version field at 1 unless a deliberate config migration is added.

## Code boundaries

- main.rs only wires plugins, resources and systems together.
- config.rs owns loading and validating game data.
- camera.rs owns editor inspection controls.
- rendering.rs owns common lighting and water rendering.
- world.rs owns island geometry and world scatter.
- New systems should live in their own files and expose a small Bevy Plugin or startup/update systems.
- Keep game rules separate from rendering. A resource node should have game data and an optional visual representation, not embed survival rules in a material function.
- Do not hard-code balances, spawn totals or graphics quality values in multiple modules.

## Validation before committing

From the engine directory:

    cargo fmt
    cargo test
    cargo check
    cargo run --release

From the repository root:

    cargo fmt --manifest-path engine/Cargo.toml -- --check
    cargo test --manifest-path engine/Cargo.toml
    cargo check --manifest-path engine/Cargo.toml

The GitHub Actions workflow runs native tests and compile checks on Windows. A successful compile is not a substitute for testing the actual scene, controls, GPU and frame rate on a target PC.

## Browser target

The engine browser build is a separate target and must be tested independently. Do not route the live Railway game to the new engine until WebAssembly loading, input, assets and multiplayer have all been checked.

## Assistant workflow

For each requested improvement:
1. Read this guide and the affected module/config.
2. Make the change in an isolated module or game-data file.
3. Add or update tests for deterministic logic and config validation.
4. Run CI compile/tests and inspect the result.
5. Report exactly what changed and what remains untested in a real game session.

Do not describe a feature as playable merely because its code compiles.
