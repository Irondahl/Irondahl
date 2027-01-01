# Player Character Creation

## Purpose

Character creation is the player's first direct expression of a new life. It should feel like one coherent, character-centred process rather than a collection of disconnected controls. The creator is a player-facing lifecycle screen; Character Lab remains a developer tool.

This specification improves presentation and interaction around the existing character, appearance, and campaign systems. It does not define a new character model. The character's personal name is entered as separate first-name and last-name fields. Titles are not a creation choice and should eventually emerge from the character's actions and the world's response to them.

## Flow

The creation flow has four navigable sections:

1. **World** — name the world.
2. **Identity** — enter the character's first and last name.
3. **Appearance** — inspect the character and choose supported appearance parts.
4. **Review** — review the world, identity, and selected appearance before beginning the life.

Changing sections must preserve all entered values and appearance selections. The player can navigate directly through the section tabs, use the existing keyboard controls, or use Android touch controls. Existing lifecycle Back/Cancel and new-campaign confirmation behavior remain authoritative. Confirmation must not activate controls beneath a modal dialog.

The Review section presents only information backed by existing state and provides explicit Cancel and Begin Life actions. No biography, personality, background-selection, attribute-allocation, or other unsupported character system is implied. If a future background system is implemented, its presentation requires a separate design and gameplay contract.

## Character preview

The character preview appears only in the Appearance and Review sections. Its primary visual area presents the detailed portrait on the left and the actual south-facing spatial character composition on the right; both update immediately when their corresponding appearance choices change. World and Identity use the full workspace for their fields without reserving space for previews. The portrait uses detailed artwork as the canonical visual reference for the character's identity. It composes selected transparent portrait layers in authored draw order through the same stable-ID portrait resolver used by dialogue.

The creator must not enlarge a low-resolution gameplay sprite to stand in for detailed character artwork. It updates immediately when a portrait selection changes and preserves authored portrait proportions and pixel-art edges. The fixed head structure and facial-detail layers are authored on a dedicated 128×192 (2:3) portrait canvas, double the dimensions of the original 64×96 starter parts. The creation preview gives the portrait the dominant share of the preview region and a larger display height than the spatial model, so individual facial features remain legible without enlarging or altering the gameplay sprite. Existing 64×96 hair, clothing, and accessory layers remain valid and are normalized into the same 2:3 composition by the portrait renderer.

Spatial gameplay is a distinct presentation of the same character identity. It uses the directional animation profile and independently authored `spatial_asset` layers selected by the same stable IDs. The fixed Narrow head, body/clothing variant, hair, headgear, and accessory each have their own transparent atlas; arms and legs are independently selectable spatial anatomy. The renderer composites these parts for all four directions and idle/walk poses. The detailed portrait is never cropped, stretched, or projected into gameplay frames. The old whole-character atlas remains a compatibility fallback only when no usable modular catalogue exists.

Portrait appearance and spatial-only anatomy remain independent selection modes, even if content reuses the same slot name. Portrait layers appear in dialogue and creation; spatial-only anatomy appears only in spatial actors. Both are resolved from stable selected IDs, but each renderer consumes only assets authored for its representation. A missing portrait PNG must not invalidate a spatial asset, and a missing spatial asset must not invalidate a portrait layer.

## Appearance choices

The merged campaign catalogue remains the only source of choices. The creator exposes the same player-selectable parts that the runtime resolver accepts:

- Portrait appearance choices use the existing `appearance` selection mode and current tag/condition eligibility rules.
- Spatial-only arms and legs use `spatial_appearance`; they compose with shared-ID head, body, hair, clothing, and accessory layers.
- Condition overlays remain automatic and are not player appearance choices.
- Explicit parts remain controlled by authoritative equipment or other existing selection sources.
- Optional headgear/accessory none-choices continue to use their stable slot-specific markers.

The face is composed from independent structural and feature layers rather than skin-tinted face presets. The Narrow silhouette is the sole head structure and is not a player-facing choice. Eyes offer Almond, Deep-set, and Narrow; eye spacing is fixed to the authored proportion and is not a setting. Iris colour is independently selectable from Blue, Ice blue, Green, Emerald, Hazel, Amber, Grey, and Dark brown; the iris mask excludes the pupil and catchlight. Eyebrows offer Natural, Straight, and Heavy. Mouths offer Neutral, Firm, and Slight smile. Facial hair offers Moustache, Stubble, Short beard, Full beard, Goatee, and None. Scars offer Cheek, Brow, Lip, and None. Age details offer Mature, Weathered, and None. The nose remains part of the authored head structure and has no shape selector. Skin tone is independent of head shape and every facial feature. The skin palette contains Pale (#E6C7AE), Olive (#B98A65), and Deep (#54372E); Umber is removed. Hair and facial-hair colour use the existing shared hair palette.

The selected part is identifiable by a style-focused display label and selection position; hair labels describe cut/length, while the separate material palette controls colour. Clothing choices are grouped and labelled as clothing rather than anatomy. Hair and all facial controls remain under HEAD & FACE; body garments, headgear, and wearable accessories such as collars and scarves are grouped under CLOTHING. Spatial-only anatomy remains separate. Appearance choices are organised into semantic category tabs that appear directly beneath the overall World, Identity, Appearance, and Review tabs only while the Appearance section is active. They stay in the fixed navigation area above the workspace inspector and never scroll away with its contents; they are fully collapsed on World, Identity, and Review. Only the active category's text-based inline selectors are shown. The player is not required to scroll through every appearance slot and material palette at once; visual thumbnails are not required. Shared previous/next controls retain touch-friendly targets. Appearance-part selections are stored as stable IDs in `Character.appearance_parts`.

The former `portrait.face.ashen`, `portrait.face.olive`, and `portrait.face.pale` identifiers remain as legacy save references, but are no longer player-selectable presets. Existing characters using one of those IDs resolve to the fixed Narrow head shape and retain their saved skin colour, except the removed Umber value is normalized to Deep. New characters use the fixed head structure and stable feature IDs; optional facial hair, scars, and age details default to None.

Portrait parts may declare one or more named `material_masks`. The Appearance section exposes a dedicated Colors category with a compact inline selector for each material ID used by eligible portrait parts. Each selector provides previous/next controls and a live text label for the selected colour. Palette selection updates the same preview composer used by dialogue. RGB choices are stored in `Character.appearance_materials`, and the player's dialogue portrait uses those saved values. The `iris` material is independent of eye shape, skin, and hair. NPC portraits use stable defaults. The creator does not guess regions in existing artwork: no colour controls are shown for parts until authored masks are provided.

Only stable appearance IDs and RGB material choices are saved. Renderer handles, asset paths, mask pixels, and composed image data are never persisted. The new material map is defaulted during deserialization so older character saves keep the material defaults. Death appearance snapshots retain material choices as part of the former character's visual identity.

The creation catalogue must use the same eligibility rules as runtime resolution. A choice that the runtime resolver would discard must never be offered as selectable. Distinct portrait and spatial selectors must not be merged merely because they share a slot name.

## Identity and campaign initialization

World name, first name, and last name are the supported creation fields. New characters default to the first name Michael and last name Blackwood; both fields remain editable, and the last name may be cleared. An empty first name falls back to Michael. The final Begin Life action composes the two name fields into the character's existing persisted name, passes no player-assigned title, and preserves selected stable appearance IDs and chosen material colours in the existing new-campaign initialization path. Titles are not assigned during creation: a future title system must derive earned epithets from the character's actual deeds, reputation, and relationships, rather than a player-selected label.

Campaign generation, character defaults, world bootstrap, save-path selection, and subsequent gameplay state ownership remain unchanged. The creator does not introduce biography, personality, background, or attribute-allocation systems. Existing saves remain readable through defaulted appearance material data.

## Visual and platform direction

Use the established onyx `#070707` background, dark Gothic stone surfaces, restrained bronze/gold accents, and Alegreya typography. Keep ornament subordinate to the character preview and readable controls.

The layout must adapt to Android landscape and desktop through the shared workspace primitive. In Appearance and Review, the portrait-dominant preview gives the portrait 58% of the pair width and a 94%-height canvas; the spatial preview uses the remaining 42% and an 82%-height canvas. Both remain side by side while the active section's controls occupy the contextual inspector. In World and Identity, the preview region is hidden and the inspector expands to use the available workspace width. The spatial preview is composed from the selected authored spatial layers using the gameplay resolver; it must never substitute or stretch portrait artwork. On narrower viewports the regions stack without losing the portrait or controls. Preserve keyboard/mouse navigation, Android touch interaction, and the shared touch-target contract. Scrolling is confined to the inspector when the active category genuinely requires it; the entire creation screen must not become a long list.

## Acceptance criteria

1. Creation reads as one coherent World → Identity → Appearance → Review flow.
2. The detailed portrait and actual spatial character composition appear only on Appearance and Review and update immediately when their corresponding selections change.
3. Preview output matches the portrait renderer used by dialogue.
4. Spatial directional artwork remains independently authored and is never fabricated from portrait images. Every part shares the 32×48 frame, 6×8 atlas, directional row order, and ground baseline.
5. All choices are backed by existing content definitions and runtime eligibility rules.
6. Head shape, eyes, eyebrows, mouth, facial hair, scars, and age details are independent stable-ID layers and update the portrait immediately.
7. Eye spacing remains fixed, nose shape is not a selector, and skin tone is independent of head shape and facial details.
8. The skin palette exposes only Pale, Olive, and Deep; legacy saved Umber RGB is displayed as Deep, while all other material palettes remain unchanged.
9. Appearance-part IDs and RGB material choices survive save/load; legacy face-preset IDs resolve to the fixed Narrow head structure and older saves retain their saved skin choice, with removed Umber normalized to Deep.
10. Keyboard, pointer, Android touch, Back/Cancel, and modal-confirmation behavior remain coherent.
11. Missing material masks preserve the original portrait layer and do not prevent the game from running.
12. Appearance categories use the shared workspace and stacked selector primitives; both character representations remain visible while Appearance or Review is active.
