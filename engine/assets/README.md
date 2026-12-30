# Kromka Engine asset folders

Bevy resolves game assets relative to the engine/assets folder when run from the engine directory.

## Models

Place verified GLB files in assets/models/ with these exact names:

- pine-tree.glb — loaded for conifers.
- oak-tree.glb — loaded for some broadleaf trees.
- mossy-boulder.glb — loaded for rock placements.
- player.glb — loaded as the player model instead of the capsule placeholder.

The world generator and player system check whether the relevant files exist. When absent, they use simple procedural placeholders so the runtime can still start.

Deer, wolf and fog-monster models are reserved for the upcoming creature system. Their suggested filenames are roe-deer.glb, wolf.glb and fog-monster.glb.

## PBR textures

Place these optional ground maps in assets/textures/:

- forest-ground-diff-4k.jpg — ground base-color texture.
- forest-ground-normal-4k.jpg — ground normal map.

The maps are loaded only when the files exist. The rest of the scene will still start without them. Additional material sets can be added in the same folder when their import code is implemented.

## Audio

Place sound effects and ambience in assets/audio/. Preserve original filenames and license/attribution details.

## Existing Kromka assets

The root repository's ASSET_MANIFEST.txt lists the tree, boulder, deer, wolf and fog creature asset sources used by the current browser game. Copy the verified GLB files from those sources into the folders above. Before distribution, re-check each upstream license and preserve the accompanying license/attribution text.

Do not make the native runtime dependent on current server.js external asset proxy URLs.
