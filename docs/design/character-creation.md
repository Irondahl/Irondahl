# Player Character Creation

## Purpose

Character creation is the player's first direct expression of a new life. It should feel like one coherent, character-centred process rather than a collection of disconnected controls. The creator is a player-facing lifecycle screen; Character Lab remains a developer tool.

This specification improves presentation and interaction around the existing character, appearance, and campaign systems. It does not define a new character model.

## Flow

The creation flow has four navigable sections:

1. **World** — name the world.
2. **Identity** — enter the character's name and title.
3. **Appearance** — inspect the character and choose supported appearance parts.
4. **Review** — review the world, identity, and selected appearance before beginning the life.

Changing sections must preserve all entered values and appearance selections. The player can navigate directly through the section tabs, use the existing keyboard controls, or use Android touch controls. Existing lifecycle Back/Cancel and new-campaign confirmation behavior remain authoritative. Confirmation must not activate controls beneath a modal dialog.

The Review section presents only information backed by existing state and provides explicit Cancel and Begin Life actions. No biography, personality, background-selection, attribute-allocation, or other unsupported character system is implied. If a future background system is implemented, its presentation requires a separate design and gameplay contract.

## Character preview

The character preview is the primary visual element of the Appearance section and uses detailed portrait artwork as the canonical visual reference for the character's identity. It composes selected transparent portrait layers in authored draw order through the same stable-ID portrait resolver used by dialogue.

The creator must not enlarge a low-resolution gameplay sprite to stand in for detailed character artwork. It updates immediately when a portrait selection changes and preserves authored portrait proportions and pixel-art edges.

Spatial gameplay is a distinct presentation of the same character identity. It uses the directional animation profile and authored `spatial_asset` layers selected by the same stable IDs. Directional animation frames remain purpose-authored assets; the detailed portrait cannot be mechanically converted into missing side, back, or movement frames. Until matching spatial layers are authored, gameplay continues to use the existing four-direction whole-character atlas, with the static south-facing sprite as its fallback; modular slot placeholders remain provisional rather than competing appearance definitions.

Portrait appearance and spatial-only anatomy remain independent selection modes, even if content reuses the same slot name. Portrait layers appear in dialogue and creation; spatial-only anatomy appears only in spatial actors. Both are resolved from stable selected IDs, but each renderer consumes only assets authored for its representation. A missing portrait PNG must not invalidate a spatial asset, and a missing spatial asset must not invalidate a portrait layer.

## Appearance choices

The merged campaign catalogue remains the only source of choices. The creator exposes the same player-selectable parts that the runtime resolver accepts:

- Portrait appearance choices use the existing `appearance` selection mode and current tag/condition eligibility rules.
- Spatial-only anatomy uses `spatial_appearance` and remains a separate selector from portrait appearance.
- Condition overlays remain automatic and are not player appearance choices.
- Explicit equipment/held-item layers remain owned by authoritative equipment state and are not offered as arbitrary creation options.
- Existing optional `None` choices remain available only for their supported portrait slots.

The UI may group existing head/face and body slots for clarity. Spatial-only anatomy may be grouped separately. Mod-defined slots remain visible under labels derived from their actual slot names. These are presentation groupings, not new gameplay categories or restrictions.

The selected part is identifiable by its current display label and selection position. Previous/next controls retain touch-friendly targets. All selections are stored as existing stable part IDs in `Character.appearance_parts`; renderer handles, image bytes, and composed atlases are never persisted.

The creation catalogue must use the same eligibility rules as runtime resolution. A choice that the runtime resolver would discard must never be offered as selectable. Distinct portrait and spatial selectors must not be merged merely because they share a slot name.

## Identity and campaign initialization

World name, character name, and character title are the supported creation fields. Empty values continue to use the established lifecycle defaults. The final Begin Life action passes those values and the selected stable appearance IDs into the existing new-campaign initialization path.

Campaign generation, character defaults, world bootstrap, save-path selection, and subsequent gameplay state ownership remain unchanged. The creator does not change NPC appearance generation, save compatibility, or the modular character architecture.

## Visual and platform direction

Use the established onyx `#070707` background, dark Gothic stone surfaces, restrained bronze/gold accents, and Alegreya typography. Keep ornament subordinate to the character preview and readable controls.

The layout must adapt to Android landscape and desktop. Preserve keyboard/mouse navigation, Android touch interaction, and the shared touch-target contract. Appearance choices scroll independently while the preview remains visible. Other content may scroll when the available height is limited; the preview must remain proportionate and must not be compressed into an unreadable strip.

## Acceptance criteria

1. Creation reads as one coherent World → Identity → Appearance → Review flow.
2. The detailed portrait composition is prominent and updates immediately when portrait selections change.
3. Preview output is produced by the same portrait resolver and layered-image renderer used by dialogue.
4. Every supported player-selectable appearance remains available; portrait and spatial selectors remain independent.
5. The runtime resolver and creation UI share the same eligibility rules.
6. World, name, title, and appearance selections survive section navigation.
7. Begin Life starts the existing new campaign with the exact selected stable IDs.
8. Android landscape and desktop retain usable touch, keyboard, and mouse interaction.
9. No save-envelope change, new character system, NPC generation change, second renderer, or Character Lab repurposing is introduced.
