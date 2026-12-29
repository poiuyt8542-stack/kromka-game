# Kromka Engine 0.1

A dedicated 3D runtime for the survival game Kromka. This is not a general-purpose engine roadmap: every planned subsystem is tied to the island, survival loop, construction, creatures, weather and four-player co-op.

## What this first foundation contains

- Bevy 0.20.1 as the underlying open-source engine framework.
- A custom Kromka startup/runtime entry point.
- A deterministic procedural island height field with vertex-painted sand, grass and rock zones.
- PBR materials, a shadow-casting directional sun and global ambient lighting.
- A first-pass ocean surface.
- Deterministic placeholder forest and rock scatter.
- Free-fly camera controls for inspecting the island.

The trees and rocks in this first scene are temporary geometry. They are deliberately not presented as final realistic assets. The existing GLB models and PBR textures will be brought into the engine's asset pipeline after the first native build is confirmed.

## Run on Windows

Install the current stable Rust toolchain and the Visual Studio C++ build tools (Desktop development with C++ workload), then:

    cd engine
    cargo run --release

For faster iteration, use:

    cargo run

The first build downloads and compiles Bevy and can take a while. A release build is substantially more representative of game performance than a debug build.

## Controls

- W / A / S / D — move the editor camera.
- Q / E — rotate the camera left / right.
- Space / Left Ctrl — move up / down.
- Left Shift — faster movement.

This is a scene-inspection camera, not the final player controller.

## Browser build direction

The browser target uses WebAssembly. The default browser compatibility target is WebGL2; a separate WebGPU build can be tested on supported browsers.

    rustup target add wasm32-unknown-unknown
    cargo build --release --target wasm32-unknown-unknown --features browser-webgl2

Experimental WebGPU build:

    cargo build --release --target wasm32-unknown-unknown --features browser-webgpu

Bevy's WebGPU backend is marked experimental in its browser build documentation. Keep WebGL2 as the compatibility path until Kromka's actual browser-device test matrix proves otherwise.

## Engine layout planned for Kromka

    engine/
      src/
        main.rs                 # runtime entry point and first island scene
        systems/                # planned: time, weather, survival, interaction
        rendering/              # planned: water, fog, vegetation, quality profiles
        world/                  # planned: terrain chunks, caves, resource nodes
        creatures/              # planned: deer, wolves, fog creature AI/animation
        construction/           # planned: placement, snapping, collisions
        networking/              # planned: four-player client state
      assets/
        models/                 # GLB / glTF models
        textures/               # PBR texture sets
        audio/                  # ambience, wildlife and creature audio
      web/                      # browser loader and deployment output

The systems, rendering, world, creatures, construction and networking modules are planned work, not finished features in this initial commit.

## Important boundary

The current Three.js game remains in the repository root and is not replaced by this branch. The existing Node/WebSocket server also stays intact. The engine is developed beside the current game so we can compare performance and only migrate systems after the new runtime passes a playable vertical-slice test.

## Licensing

Bevy is distributed under either the MIT or Apache-2.0 license. See the third-party notices in this folder. Kromka's models, textures, music and sound effects must each retain their own verified license/attribution information when copied into a commercial build.
