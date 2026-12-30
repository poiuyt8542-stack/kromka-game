# Kromka Engine asset folders

Bevy loads files from the engine/assets directory when the program is run from the engine folder.

## Models

Put GLB files in assets/models/ using these exact names:

- pine-tree.glb — imported automatically for conifers.
- oak-tree.glb — imported automatically for a portion of the broadleaf trees.
- mossy-boulder.glb — imported automatically for rock placements.

The world generator checks whether each file exists. If a model is missing, it uses a simple procedural fallback so the scene can still start. This makes it safe to improve the asset set gradually.

Deer, wolf and fog-monster models will be connected when their gameplay/animation modules are added. Their files should use these names:

- roe-deer.glb
- wolf.glb
- fog-monster.glb

## Textures

Place additional material maps in assets/textures/. Keep each material's base color, normal, roughness, metallic and ambient-occlusion maps together. glTF/GLB files can embed textures and are easiest for the initial import workflow.

## Audio

Place sounds in assets/audio/. Keep license and attribution details with the asset manifest.

## Existing Kromka assets

The root repository's ASSET_MANIFEST.txt lists the tree, boulder, deer, wolf and fog creature asset sources used by the current browser game. Copy the verified GLB files from those current sources into the folders above. Check each upstream license and preserve the accompanying license/attribution text before distributing a commercial build.

Do not make the native runtime dependent on the current server.js external asset proxy.
