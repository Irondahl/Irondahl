# Character Asset Pipeline

## Goal

Build character appearance from independently authored layers and material masks. A stable appearance definition selects parts and palette values; renderers produce the appropriate portrait or spatial representation from compatible authored assets.

## Representation boundary

- **Portrait:** detailed close-up layers for creation and dialogue.
- **Spatial:** directional sprite layers and animation atlases for gameplay.
- **UI:** icons and compact illustrations where required.

These representations share stable appearance IDs and compatible material/palette semantics, not necessarily image files or canvas sizes. A portrait must never be stretched or mechanically rotated to invent missing gameplay directions.

## Layer contract

Each part declares a stable `id`, `slot`, source `asset`, integer `layer`, canvas dimensions, anchor, material class, optional colour-mask path, and optional representation/direction/clip variants. Runtime selection continues to use the existing character appearance IDs; renderer-specific asset paths remain explicit.

Recommended material classes: `skin`, `hair`, `cloth`, `leather`, `metal`, `wood`, and `accent`. Use a separate mask for every independently recolourable region. Preserve alpha and luminance so the source's shading and pixel clusters survive palette changes.

## Prototype tooling

`tools/character_assets.py` provides deterministic grid extraction, palette recolouring, mask-aware material recolouring, manifest validation, and manifest-driven layer composition. Run `python tools/character_assets.py validate <manifest.json> <asset-root> [--palette <palette.json>]` before composition. Validation checks schema version, stable-ID uniqueness, required slots/assets, safe paths, image dimensions, mask dimensions, and RGB palette values. Composition applies a part's `colour_mask` only to that material region; parts without a mask are recoloured as a whole layer. The sample manifest documents the intended shape; it is not yet the runtime content schema. Runtime adoption requires a separate integration change that resolves assets through the existing mod-aware content pipeline.

## Recolouring policy

Use grayscale source art for fully recolourable materials. For complex faces, separate skin from eyes, brows, hair, facial hair, scars, and makeup. For clothing, separate fabric, leather, metal, and trim. A palette change must preserve the source value structure, bright highlight clusters, outlines, and transparency. Masks are grayscale coverage maps aligned pixel-for-pixel with their source layer; white recolours fully, black leaves the source unchanged, and intermediate values blend the two. Avoid colourizing a flattened composite when independent material control is required.

## Source-art acceptance

Every source records provenance and licence. Directional artwork declares actual authored directions and animation clips. A profile, rear three-quarter, or alternate front pose is not silently interpreted as an orthogonal direction or animation frame.
