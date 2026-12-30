# Kromka Engine 0.2

A configurable game runtime dedicated to the survival game Kromka. It is structured so new systems and visual improvements can be developed independently and so world/graphics tuning does not require editing Rust code for every adjustment.

## Current foundation

- Bevy 0.20.1 provides the low-level rendering, asset, window and input foundation.
- Separate modules for configuration, camera, rendering and world generation.
- A validated external JSON settings file at game-data/kromka.json.
- A JSON Schema for editor/assistant tooling at game-data/kromka.schema.json.
- Three graphics profiles: low, balanced and high.
- Procedural island terrain with sand, grass and rock vertex colors.
- PBR materials, shadow-capable sunlight, distance fog and a first-pass ocean.
- Optional GLB model loading for pine trees, oak trees and mossy boulders; procedural fallbacks keep the scene runnable when files are absent.
- Deterministic tree and rock placement.
- Unit tests for game settings and validation rules.

Trees and rocks currently use procedural fallbacks until the existing GLB files are copied into engine/assets/models/. This milestone is the editable engine foundation, not the finished Kromka game.

## Run on Windows

Install the stable Rust toolchain and Visual Studio C++ Build Tools (Desktop development with C++), then:

    cd engine
    cargo run --release

For iteration:

    cargo run

The first build downloads and compiles Bevy and can take a while. A release build is more representative of game performance than a debug build.

## Controls

- W / A / S / D — move the editor camera.
- Q / E — rotate left / right.
- Space / Left Ctrl — move up / down.
- Left Shift — move faster.

## Tune the world without editing Rust

Edit game-data/kromka.json and restart the runtime. Change the rendering profile between low, balanced and high. You can also edit terrain dimensions and resolution, island height, water height, number and spread of trees/rocks, sunlight, shadows, water roughness and distance fog. The schema and limits are documented in game-data/kromka.schema.json.

Low disables shadow maps and caps terrain mesh density. Balanced uses the settings in the JSON file as authored. High enables shadow maps and raises terrain mesh density. Tune the remaining fields to match the target PC.

If the JSON is malformed or has unsupported values, the runtime logs a warning and uses built-in safe defaults.

## Designed for assistant-led iteration

Read AI_DEVELOPMENT.md before changing the engine. It maps each feature to its module, defines code boundaries and gives the exact validation commands. The goal is for future Kromka changes to be small, reviewable patches rather than rewrites of one enormous file.

## Browser direction

The browser target uses WebAssembly. WebGL2 is the compatibility path; WebGPU is an optional experimental path and must be checked on supported browsers. It is not yet a deployable replacement for the live Railway version.

    rustup target add wasm32-unknown-unknown
    cargo build --release --target wasm32-unknown-unknown --features browser-webgl2

## Important boundary

The current Three.js game stays in the repository root and is not replaced. The existing Node/WebSocket server also stays intact. Develop and test Kromka Engine beside the live game; migrate gameplay and networking only after the new runtime has a working vertical slice.

## Licensing

Bevy is dual-licensed under MIT or Apache-2.0. See THIRD_PARTY_NOTICES.md. Every model, texture and audio file added to Kromka must retain its own verified license and attribution information.
