# Character Asset Pipeline

## Goal

Build character appearance from independently authored layers and independently recolourable material regions. Stable appearance-part IDs and material IDs are shared across the game, while each renderer retains its own authored image representation.

## Representation boundary

- **Portrait:** detailed close-up layers for creation, dialogue, and character records. Head geometry and facial-detail layers are authored directly on a 128×192 (2:3) canvas; the original 64×96 portrait parts remain supported for hair, clothing, and accessories.
- **Spatial:** authored directional sprite layers and animation atlases for gameplay.
- **UI:** compact icons and illustrations where required.

These representations share stable appearance identity and material palette semantics, not necessarily image files, dimensions, or canvas layouts. Portrait art is never stretched or mechanically rotated to invent gameplay directions. Portrait masks remain representation-specific; spatial atlases declare their own source-colour groups per material and apply the same saved RGB palette during spatial composition. This preserves each atlas's independent shading and animation while keeping selected skin, hair, fabric, leather, metal, and accent colours consistent across both representations.

## Runtime part contract

Campaign and mod content defines `character_parts`. Every part has a stable `id`, `slot`, `selection` mode, portrait `asset` when applicable, integer `layer`, and optional `material_masks` object. The object maps each stable material ID (for example `skin`, `hair`, `iris`, `fabric`, `leather`, `metal`, `wood`, or `accent`) to a grayscale PNG coverage mask. White recolours fully, black leaves source pixels unchanged, and intermediate values blend between them. Multiple masks on one part allow a face, garment, or accessory to expose separately controllable regions.

Mask references use the same relative asset-path and mod override rules as portrait images. Content validation rejects empty material IDs, unsafe paths, and masks attached to portrait-less spatial parts. Runtime loads both source and mask images through the mod-aware asset loader, checks matching dimensions and RGBA8 sRGB data, and skips an invalid mask without losing the original portrait layer.

## Material colours and persistence

A character stores its chosen RGB values in `appearance_materials`, keyed by material ID. Missing entries in older saves use the stable default palette. The character-creation Appearance tab exposes previous/next palette selection for each material used by its eligible portrait parts, and its live preview uses the same composer as dialogue. The player's dialogue portrait uses the saved palette; NPC portraits use the material defaults. Death snapshots also retain the former character's material choices. Bevy handles, source paths, masks, and composed pixels are never stored in saves.

The built-in palettes are deliberately restrained and can be replaced per material in code as the art direction develops. Portrait rendering preserves source alpha and luminance, retains highlights, and tints only mask-covered pixels. Spatial parts declare exact source RGB swatches grouped by material in spatial_material_colors; the spatial compositor recolours only those swatches, preserving alpha and per-swatch shading. Outlines and unrelated materials are omitted from the source-colour groups. The player's selected palette is used by gameplay and creation previews, NPCs use stable defaults, and corpses retain the palette captured at death.

## Authoring workbench

`tools/character_assets.py` provides deterministic grid extraction, luminance-preserving recolouring, multiple independent material masks, validation, and manifest-driven composition. `tools/generate_character_masks.py` builds the bundled starter masks from exact source-palette selections and verifies them with `--check`. The example manifest uses a per-part `material_masks` map. Legacy `material` / `colour_mask` entries remain readable by the workbench.

Validate a manifest with:

```sh
python tools/generate_character_masks.py --check
python tools/character_assets.py validate <manifest.json> <asset-root> [--palette <palette.json>]
```

Export it into runtime `character_parts` content with:

```sh
python tools/character_assets.py export-content <manifest.json> <asset-root> <content-snippet.json> \
  --asset-prefix characters
```

For a mod package, pass `--mod-id <mod-id>`; exported references then use the explicit `mod:<id>/...` form. Copy authored PNGs under the matching `assets/characters/` directory in the mod package. The exporter validates the source and mask files before writing JSON. It does not install assets or modify campaign content automatically: review the output, merge the `character_parts` array into the mod's content file, and include source art, masks, provenance, and licence information in the package.

## Source-art acceptance

Each asset and mask must have documented provenance and a compatible licence. Workbench manifests should retain source attribution, intended representation, dimensions, anchor, and other authoring metadata even where the runtime content schema does not consume it. The single Narrow 128×192 portrait head is a skin-recolourable structural layer; head geometry is fixed rather than selectable. Eyes, eyebrows, mouth, facial hair, scars, and age details are separate aligned transparent layers; eyebrows and facial hair have independent hair-colour masks. Each eye-shape layer exposes an independent `iris` material mask that excludes the pupil and catchlight, allowing iris colour to change without changing eye shape. Eye spacing is fixed and the nose remains part of the head artwork rather than a selectable shape. Keep every facial layer on the same 128×192 canvas and preserve the shared 2:3 anchor. Existing 64×96 portrait parts remain supported and are scaled into the same composition; every material mask must still match its own source image dimensions exactly. Clothing should separate fabric, leather, metal, and trim. No actual mask is considered production-ready until inspected against its source art. True gameplay directions and animation clips must be authored explicitly.

## Current content boundary

The original 64×96 starter portrait layers retain their 17 generated RGBA material masks across 15 parts. The new facial system adds one fixed Narrow 128×192 head shape and three eye styles, three eyebrow styles, three mouths, five facial-hair styles, three scars, and two age-detail overlays. Its 12 aligned masks cover the single recolourable head structure, three eyebrow layers, five facial-hair layers, and three iris layers. `tools/generate_character_portraits.py` regenerates the facial images and masks deterministically and supports `--check`; `tools/generate_character_masks.py` continues to own the original 64×96 palette-segmented masks. Both catalogues are referenced directly by `data/base_content.json`. Spatial directional art remains separately authored.
