# Kromka Engine 0.3

A configurable game runtime dedicated to the survival game Kromka. It is split into modules so rendering and gameplay can be improved independently, and world/physics tuning can be adjusted through JSON.

## Current systems

- Bevy 0.20.1 provides the low-level renderer, assets, window, input and animation foundation.
- Separate modules for configuration, editor camera, player, interaction, creatures, rendering and world generation.
- External validated settings at game-data/kromka.json and JSON Schema.
- Low, balanced and high graphics profiles, independent from the visual style.
- Natural and Sky-inspired visual styles: pastel terrain, bright turquoise water, soft drifting cloud banks, Bloom and Tony McMapface tonemapping. High native quality adds volumetric fog.
- Procedural island terrain, PBR materials, sun shadows, distance fog and a first-pass ocean.
- Optional GLB imports for trees, boulders and player model, with procedural fallbacks.
- Optional ground base-color and normal textures.
- Third-person player prototype with walk/sprint, jump, gravity, terrain following and simple collision against tree trunks and rocks.
- Local test pickups for wood, stone, fiber berries and water. Press F near an item; it disappears and respawns after 45 seconds.
- Deer GLB animation playback: the runtime searches the named glTF clips and chooses Walk, then Trot, then Idle/Graze as a fallback.
- Deer roaming/escape behavior and wolf patrol/chase behavior.
- On-screen inventory and survival HUD (health, hunger and thirst).
- Dynamic day/night cycle (10 real minutes per in-game day) with changing sun angle, light intensity, sky and ambient illumination.
- Automatic weather cycle with clear weather, rain particles and denser fog; the HUD shows local in-game time and weather.
- Berries restore hunger; collected water restores thirst; bandages restore health.
- Crafting: C creates a bandage (3 fiber + 2 berries); V creates a campfire kit (5 wood + 3 stone). Press B to place a crafted campfire a few meters in front of the player.
- Native save slot: F5 writes player position/orientation and inventory to saves/slot1.json; F9 restores it.

This is an experimental single-player vertical-slice prototype, not yet a complete replacement for the current Kromka game. Collision is simplified; combat, placing structures beyond the modular foundation/wall/doorway/window/roof pieces, advanced survival systems, persistent weather/time saves and multiplayer migration are not implemented yet. Native desktop save/load is available; browser persistence is not implemented.

## Download existing Kromka assets

On Windows, open PowerShell in the engine folder and run:

    .\tools\download-assets.ps1

The script downloads the environment models, deer, wolf, fog creature and PBR maps listed in the root ASSET_MANIFEST.txt. Files are written to assets/models/ and assets/textures/. Existing files are skipped. To replace them, run:

    .\tools\download-assets.ps1 -Force

The deer model should contain the named animation clips listed in the asset manifest. The animation system selects a walking/trotting clip at load time. If the model is missing, a procedural capsule placeholder is used.

## Run on Windows

Install the stable Rust toolchain and Visual Studio C++ Build Tools (Desktop development with C++), then from the engine folder:

    cargo run --release

For iteration:

    cargo run

The first build downloads and compiles Bevy and can take a while. A release build is more representative of performance than a debug build.

## Controls

- W / A / S / D or Up / Down — move.
- Q / E — turn the player.
- Left Shift — sprint.
- Space — jump.
- F — collect a nearby resource.
- F5 — save the current game to saves/slot1.json (native desktop build).
- F9 — load that save (native desktop build).
- H — eat berries; J — drink water; M — use a bandage.
- C — craft a bandage; V — craft a campfire kit; B — place a campfire kit.
- T — enter/leave building mode; 1 foundation, 2 wall, 3 doorway, 4 window opening, 5 roof; R rotate; Enter place; Esc leave.

Building pieces snap to a 4 m grid and use wood/stone/fiber costs. Place a foundation before walls, doorways, windows and a roof. The first construction pass is session-only and is not yet stored in save slots. The player capsule is a placeholder unless assets/models/player.glb exists. Obstacle collision currently uses circles around tree trunks and rocks and does not yet cover buildings, stairs or complex slopes.

## Tune the world without editing Rust

Edit game-data/kromka.json and restart the runtime. Choose rendering.profile as low, balanced or high and rendering.style as natural or sky. The shipped config selects the Sky-inspired style with balanced quality; set rendering.style to natural to return to the natural palette. Also tune island size/detail, water height, vegetation, rocks, lighting, shadows, fog, player speed, jump speed and gravity. The schema and allowed values are documented in game-data/kromka.schema.json.

## Extend the engine with ChatGPT

Read AI_DEVELOPMENT.md before changing the engine. It maps each feature to its module and defines the validation workflow. The goal is small, reviewable changes rather than repeatedly rewriting one large source file.

## Browser direction

The browser target uses WebAssembly. WebGL2 is the compatibility path; WebGPU is optional and must be checked on supported browsers. Native save files use the local filesystem and are disabled on WebAssembly until a browser storage backend is implemented. The engine is not yet a deployable replacement for the live Railway game.

## Important boundary

The current Three.js game remains in the repository root. Its Node/WebSocket server also remains unchanged. Develop and test the engine beside the live game, then migrate systems only after a working single-player and multiplayer vertical slice.

## Licensing

Bevy is dual-licensed under MIT or Apache-2.0. See THIRD_PARTY_NOTICES.md. Every model, texture and audio file added to Kromka must retain verified license and attribution information.
