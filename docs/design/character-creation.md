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

The creator must not enlarge a low-resolution gameplay sprite to stand in for detailed character artwork. It updates immediately when a portrait selection changes and preserves authored portrait proportions and pixel-art edges.

Spatial gameplay is a distinct presentation of the same character identity. It uses the directional animation profile and authored `spatial_asset` layers selected by the same stable IDs. Directional animation frames remain purpose-authored assets; the detailed portrait cannot be mechanically converted into missing side, back, or movement frames. Until matching spatial layers are authored, gameplay continues to use the existing four-direction whole-character atlas, with the static south-facing sprite as its fallback; modular slot placeholders remain provisional rather than competing appearance definitions.

Portrait appearance and spatial-only anatomy remain independent selection modes, even if content reuses the same slot name. Portrait layers appear in dialogue and creation; spatial-only anatomy appears only in spatial actors. Both are resolved from stable selected IDs, but each renderer consumes only assets authored for its representation. A missing portrait PNG must not invalidate a spatial asset, and a missing spatial asset must not invalidate a portrait layer.

## Appearance choices

The merged campaign catalogue remains the only source of choices. The creator exposes the same player-selectable parts that the runtime resolver accepts:

- Portrait appearance choices use the existing `appearance` selection mode and current tag/condition eligibility rules.
- Spatial-only anatomy uses `spatial_appearance` and remains a separate selector from portrait appearance.
- Condition overlays remain automatic and are not player appearance choices.
- Explicit parts remain controlled by authoritative equipment or other existing selection sources.
- Optional headgear/accessory none-choices continue to use their stable slot-specific markers.

The selected part is identifiable by a style-focused display label and selection position; hair labels describe cut/length, while the separate material palette controls colour. Clothing choices are grouped and labelled as clothing rather than anatomy. Hair and face choices remain under HEAD & FACE; body garments, headgear, and wearable accessories such as collars and scarves are grouped under CLOTHING. Spatial-only anatomy remains separate. Appearance choices are organised into semantic category tabs that appear directly beneath the overall World, Identity, Appearance, and Review tabs only while the Appearance section is active. They stay in the fixed navigation area above the workspace inspector and never scroll away with its contents; they are fully collapsed on World, Identity, and Review. Only the active category's text-based inline selectors are shown. The player is not required to scroll through every appearance slot and material palette at once; visual thumbnails are not required. Shared previous/next controls retain touch-friendly targets. Appearance-part selections are stored as stable IDs in `Character.appearance_parts`.

Portrait parts may declare one or more named `material_masks`. The Appearance section exposes a dedicated Colors category with a compact inline selector for each material ID used by eligible portrait parts. Each selector provides previous/next controls and a live text label for the selected colour. Palette selection updates the same preview composer used by dialogue. RGB choices are stored in `Character.appearance_materials`, and the player's dialogue portrait uses those saved values. NPC portraits use stable defaults. The creator does not guess regions in existing artwork: no colour controls are shown for parts until authored masks are provided.

Only stable appearance IDs and RGB material choices are saved. Renderer handles, asset paths, mask pixels, and composed image data are never persisted. The new material map is defaulted during deserialization so older character saves keep the material defaults. Death appearance snapshots retain material choices as part of the former character's visual identity.

The creation catalogue must use the same eligibility rules as runtime resolution. A choice that the runtime resolver would discard must never be offered as selectable. Distinct portrait and spatial selectors must not be merged merely because they share a slot name.

## Identity and campaign initialization

World name, first name, and last name are the supported creation fields. New characters default to the first name Michael and last name Blackwood; both fields remain editable, and the last name may be cleared. An empty first name falls back to Michael. The final Begin Life action composes the two name fields into the character's existing persisted name, passes no player-assigned title, and preserves selected stable appearance IDs and chosen material colours in the existing new-campaign initialization path. Titles are not assigned during creation: a future title system must derive earned epithets from the character's actual deeds, reputation, and relationships, rather than a player-selected label.

Campaign generation, character defaults, world bootstrap, save-path selection, and subsequent gameplay state ownership remain unchanged. The creator does not introduce biography, personality, background, or attribute-allocation systems. Existing saves remain readable through defaulted appearance material data.

## Visual and platform direction

Use the established onyx `#070707` background, dark Gothic stone surfaces, restrained bronze/gold accents, and Alegreya typography. Keep ornament subordinate to the character preview and readable controls.

The layout must adapt to Android landscape and desktop through the shared workspace primitive. In Appearance and Review, the portrait and spatial previews share a compact primary region side by side, while the active section's controls occupy the contextual inspector. In World and Identity, the preview region is hidden and the inspector expands to use the available workspace width. The spatial preview is composed from the selected authored spatial layers using the gameplay resolver; it must never substitute or stretch portrait artwork. On narrower viewports the regions stack without losing the portrait or controls. Preserve keyboard/mouse navigation, Android touch interaction, and the shared touch-target contract. Scrolling is confined to the inspector when the active category genuinely requires it; the entire creation screen must not become a long list.

## Acceptance criteria

1. Creation reads as one coherent World → Identity → Appearance → Review flow.
2. The detailed portrait and actual spatial character composition appear only on Appearance and Review and update immediately when their corresponding selections change.
3. Preview output matches the portrait renderer used by dialogue.
4. Spatial directional artwork remains independent and is never fabricated from portrait images.
5. All choices are backed by existing content definitions and runtime eligibility rules.
6. Appearance-part IDs and RGB material choices survive save/load; older saves resolve with default palettes.
7. Keyboard, pointer, Android touch, Back/Cancel, and modal-confirmation behavior remain coherent.
8. Missing material masks preserve the original portrait layer and do not prevent the game from running.
9. Appearance categories use the shared workspace and stacked selector primitives; both character representations remain visible while Appearance or Review is active.
