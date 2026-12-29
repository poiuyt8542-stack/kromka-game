# Kromka Engine asset folders

Copy verified local game assets into these folders when the native runtime asset-import milestone begins.

## Models

Place GLB files in the models folder:

- pine-tree.glb
- oak-tree.glb
- mossy-boulder.glb
- roe-deer.glb
- wolf.glb
- fog-monster.glb

## PBR textures

Place material maps in the textures folder. Keep base color, normal, roughness, metallic and ambient-occlusion maps together by material. Use the exact color-space settings expected by glTF.

The current game manifest describes the existing model and texture sources. Re-check each upstream license and keep the original attribution/license text before bundling files in a commercial build. Do not make the runtime dependent on remote asset proxy URLs.
