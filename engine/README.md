# Kromka Engine 0.2

A configurable game runtime dedicated to the survival game Kromka. The runtime is split into modules so visual systems and gameplay can be improved separately, and many world and balance adjustments can be made through JSON without editing Rust.

## Current foundation

- Bevy 0.20.1 supplies the low-level renderer, asset, window and input foundation.
- Separate modules for configuration, editor camera, player, rendering and world generation.
- Validated external game settings at game-data/kromka.json and JSON Schema.
- Low, balanced and high graphics profiles.
- Procedural island terrain, PBR lighting, shadow-capable sunlight, distance fog and a first-pass ocean.
- Optional GLB imports for trees, boulders and player model, with procedural placeholders.
- Optional ground base-color and normal textures.
- Basic third-person player movement prototype with walk/sprint and a follow camera.
- Unit tests for configuration defaults, validation and graphics profiles.
- Windows CI unit tests and compile checks.

This is a development foundation, not yet a complete playable replacement for the current Kromka. The player capsule, trees and rocks remain procedural placeholders until their GLB files are present.

## Download the existing Kromka assets

On Windows, open PowerShell in the engine folder and run:

    .\tools\download-assets.ps1

The script downloads the environment models, deer, wolf, fog creature and PBR maps described in the root ASSET_MANIFEST.txt. Files are written to assets/models/ and assets/textures/. Existing files are skipped. To replace them, run:

    .\tools\download-assets.ps1 -Force

The script validates GLB and JPEG file headers before moving downloads into place. If one source is unavailable, it reports that asset and continues with the others. The deer, wolf and fog-monster models are collected for the upcoming creature system; only the pine, oak and boulder models are currently connected to world placement.

The existing CC0 statements in ASSET_MANIFEST.txt should still be verified against the upstream source pages before commercial distribution.

## Run on Windows

Install the stable Rust toolchain and Visual Studio C++ Build Tools (Desktop development with C++), then:

    cargo run --release

Run this from the engine folder. For iteration, use:

    cargo run

The first build downloads and compiles Bevy and can take a while. A release build is more representative of performance than a debug build.

## Controls

- W / A / S / D or Up / Down — move the player.
- Q / E — turn the player.
- Left Shift — sprint.

The player and movement are a prototype. Collision, gravity/jump, animation, interaction, tools, survival stats and multiplayer have not yet been connected.

## Tune the world without editing Rust

Edit game-data/kromka.json and restart the runtime. Change the graphics profile between low, balanced and high, plus island size/detail, water height, vegetation, rocks, lighting, shadows, fog and player speeds. The schema and allowed values are documented in game-data/kromka.schema.json.

## Extend the engine with ChatGPT

Read AI_DEVELOPMENT.md before changing the engine. It maps features to modules and defines the validation workflow. The aim is small, reviewable changes rather than repeatedly rewriting one large source file.

## Browser direction

The browser target uses WebAssembly. WebGL2 is the compatibility path; WebGPU is optional and must be checked on supported browsers. The engine is not yet a deployable replacement for the live Railway game.

## Important boundary

The current Three.js game remains in the repository root. Its Node/WebSocket server also remains unchanged. Develop and test the engine beside the live game, then migrate systems only after a working single-player and multiplayer vertical slice.

## Licensing

Bevy is dual-licensed under MIT or Apache-2.0. See THIRD_PARTY_NOTICES.md. Every model, texture and audio file added to Kromka must retain verified license and attribution information.
