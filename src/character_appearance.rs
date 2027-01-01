//! Renderer-neutral assembly of character illustration parts.
//!
//! NPCs use deterministic weighted selection; the player resolves explicitly
//! selected stable part IDs. Image loading and compositing remain frontend work.

use std::collections::{BTreeMap, HashSet};

use crate::content::CharacterPartContent;
use crate::model::{CharacterAppearanceLayerSnapshot, CharacterAppearanceSnapshot, EquippedItem};
use crate::rng::DeterministicRng;

/// Slots that may deliberately contain no portrait layer. Keep this convention
/// renderer-neutral so NPC generation, character creation, and Character Lab
/// agree on which layers are optional.
pub(crate) fn appearance_slot_has_none_choice(slot: &str) -> bool {
    matches!(
        slot,
        "headgear" | "accessory" | "facial_hair" | "scars" | "age"
    )
}

/// Optional facial details default to an unadorned appearance for new and legacy saves.
pub(crate) fn appearance_slot_defaults_to_none(slot: &str) -> bool {
    matches!(slot, "facial_hair" | "scars" | "age")
}

fn appearance_slot_none_weight(slot: &str) -> u64 {
    match slot {
        "headgear" | "accessory" => 1,
        "facial_hair" => 4,
        "scars" => 7,
        "age" => 5,
        _ => 0,
    }
}

fn preferred_default_part_id(slot: &str) -> Option<&'static str> {
    match slot {
        "eyes" => Some("portrait.eyes.almond"),
        "eyebrows" => Some("portrait.eyebrows.natural"),
        "mouth" => Some("portrait.mouth.neutral"),
        _ => None,
    }
}

/// Stable save marker for an explicit empty choice. Missing markers preserve
/// legacy fallback behavior for equipment slots; new facial slots default empty.
pub(crate) fn appearance_slot_none_id(slot: &str) -> String {
    format!("none:irondahl:{slot}")
}

pub(crate) fn appearance_slot_choice_count(slot: &str, part_count: usize) -> usize {
    if part_count == 0 {
        0
    } else {
        part_count
            + if appearance_slot_has_none_choice(slot) {
                1
            } else {
                0
            }
    }
}

/// Ordered, stable colour choices for a material. The first entry is its safe default.
pub(crate) fn material_palette(material: &str) -> &'static [(&'static str, [u8; 3])] {
    const SKIN: &[(&str, [u8; 3])] = &[
        ("Pale", [230, 199, 174]),
        ("Olive", [185, 138, 101]),
        ("Deep", [84, 55, 46]),
    ];
    const IRIS: &[(&str, [u8; 3])] = &[
        ("Blue", [68, 112, 166]),
        ("Ice blue", [112, 174, 204]),
        ("Green", [76, 132, 91]),
        ("Emerald", [38, 126, 91]),
        ("Hazel", [139, 111, 66]),
        ("Amber", [184, 125, 43]),
        ("Grey", [112, 125, 137]),
        ("Dark brown", [91, 61, 43]),
    ];
    const HAIR: &[(&str, [u8; 3])] = &[
        ("Charcoal", [41, 38, 39]),
        ("Ash", [117, 111, 105]),
        ("Russet", [153, 86, 60]),
        ("Flaxen", [192, 160, 107]),
        ("Silver", [184, 181, 178]),
    ];
    const FABRIC: &[(&str, [u8; 3])] = &[
        ("Charcoal", [57, 56, 59]),
        ("Slate", [52, 64, 74]),
        ("Forest", [55, 74, 59]),
        ("Wine", [87, 56, 56]),
        ("Linen", [180, 167, 138]),
    ];
    const LEATHER: &[(&str, [u8; 3])] = &[
        ("Black", [40, 39, 42]),
        ("Umber", [81, 59, 48]),
        ("Russet", [128, 82, 59]),
        ("Weathered", [128, 112, 90]),
    ];
    const METAL: &[(&str, [u8; 3])] = &[
        ("Iron", [119, 129, 138]),
        ("Dark steel", [76, 83, 91]),
        ("Bronze", [152, 115, 75]),
        ("Silver", [181, 183, 181]),
    ];
    const WOOD: &[(&str, [u8; 3])] = &[
        ("Dark", [73, 55, 44]),
        ("Oak", [128, 96, 71]),
        ("Pale", [170, 138, 96]),
    ];
    const ACCENT: &[(&str, [u8; 3])] = &[
        ("Gold", [165, 130, 75]),
        ("Crimson", [120, 59, 59]),
        ("Verdigris", [57, 94, 84]),
        ("Bone", [194, 181, 148]),
    ];
    const NEUTRAL: &[(&str, [u8; 3])] = &[
        ("Charcoal", [48, 47, 49]),
        ("Slate", [91, 101, 112]),
        ("Warm grey", [139, 128, 116]),
        ("Bone", [194, 181, 148]),
    ];
    match material.to_ascii_lowercase().as_str() {
        "skin" | "flesh" => SKIN,
        "iris" => IRIS,
        "hair" | "fur" => HAIR,
        "cloth" | "fabric" | "wool" | "linen" => FABRIC,
        "leather" => LEATHER,
        "metal" | "iron" | "steel" | "bronze" | "silver" => METAL,
        "wood" => WOOD,
        "accent" | "trim" => ACCENT,
        _ => NEUTRAL,
    }
}

pub(crate) fn default_material_colour(material: &str) -> [u8; 3] {
    material_palette(material)[0].1
}

/// Keep the removed Umber skin value from resurfacing in older saved portraits.
pub(crate) fn normalize_material_colour(material: &str, colour: [u8; 3]) -> [u8; 3] {
    if matches!(material.to_ascii_lowercase().as_str(), "skin" | "flesh") && colour == [131, 86, 63]
    {
        [84, 55, 46]
    } else {
        colour
    }
}

/// Materials offered in character creation, derived from eligible portrait parts.
pub(crate) fn selectable_material_ids(parts: &[CharacterPartContent]) -> Vec<String> {
    let mut materials = std::collections::BTreeSet::new();
    for part in parts.iter().filter(|part| {
        part.selection == crate::content::CharacterPartSelection::Appearance
            && !part.asset.trim().is_empty()
            && part.requires_tags.is_empty()
            && part.excludes_tags.is_empty()
            && part.requires_conditions.is_empty()
            && part.excludes_conditions.is_empty()
    }) {
        materials.extend(part.material_masks.keys().cloned());
    }
    materials.into_iter().collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CharacterPortraitLayer {
    pub id: String,
    pub slot: String,
    pub asset: String,
    pub layer: i32,
    pub material_masks: BTreeMap<String, String>,
}

/// Stable, non-random defaults used for new players and saves created before
/// player appearance selection existed. Optional facial slots receive explicit empty markers.
pub(crate) fn default_character_appearance_ids(parts: &[CharacterPartContent]) -> Vec<String> {
    let mut selected = Vec::new();
    for (slot, candidates) in selectable_player_parts(parts) {
        if appearance_slot_defaults_to_none(&slot) {
            selected.push(appearance_slot_none_id(&slot));
            continue;
        }
        let preferred = preferred_default_part_id(&slot)
            .and_then(|id| candidates.iter().find(|part| part.id == id).copied());
        if let Some(part) = preferred.or_else(|| candidates.first().copied()) {
            selected.push(part.id.clone());
        }
    }
    selected.extend(
        selectable_spatial_appearance_parts(parts)
            .values()
            .filter_map(|candidates| candidates.first().map(|part| part.id.clone())),
    );
    selected
}

/// Return independent player-selectable groups from the shared catalogue.
/// Portrait and spatial selectors remain separate even when a mod reuses a slot,
/// because both can contribute layers to the final in-world composition.
pub(crate) fn selectable_player_appearance_groups(
    parts: &[CharacterPartContent],
) -> Vec<(
    String,
    crate::content::CharacterPartSelection,
    Vec<CharacterPartContent>,
)> {
    let mut groups = Vec::new();
    for (slot, candidates) in selectable_player_parts(parts) {
        groups.push((
            slot,
            crate::content::CharacterPartSelection::Appearance,
            candidates.into_iter().cloned().collect(),
        ));
    }
    for (slot, candidates) in selectable_spatial_appearance_parts(parts) {
        groups.push((
            slot,
            crate::content::CharacterPartSelection::SpatialAppearance,
            candidates.into_iter().cloned().collect(),
        ));
    }
    groups.sort_by(|left, right| {
        left.0.cmp(&right.0).then_with(|| {
            let rank = |selection| match selection {
                crate::content::CharacterPartSelection::Appearance => 0,
                crate::content::CharacterPartSelection::SpatialAppearance => 1,
                _ => 2,
            };
            rank(left.1).cmp(&rank(right.1))
        })
    });
    groups
}

pub(crate) fn player_appearance_choice_count(
    slot: &str,
    selection: crate::content::CharacterPartSelection,
    part_count: usize,
) -> usize {
    if selection == crate::content::CharacterPartSelection::Appearance {
        appearance_slot_choice_count(slot, part_count)
    } else {
        part_count
    }
}

/// Resolve a player's explicitly selected part IDs without invoking NPC portrait
/// generation. Missing IDs use stable defaults; new optional facial slots remain
/// empty when older saves have no selection for them.
pub(crate) fn resolve_character_portrait(
    parts: &[CharacterPartContent],
    selected_ids: &[String],
) -> Vec<CharacterPortraitLayer> {
    let selected_ids = selected_ids
        .iter()
        .map(String::as_str)
        .collect::<HashSet<_>>();
    let mut selected = Vec::new();
    for (slot, candidates) in selectable_player_parts(parts) {
        let none_id = appearance_slot_none_id(&slot);
        let has_none_choice = selected_ids.contains(none_id.as_str())
            || selected_ids.iter().any(|id| {
                id.strip_prefix("__")
                    .and_then(|value| value.strip_suffix(&format!("_none__:{slot}")))
                    .is_some_and(|prefix| !prefix.is_empty())
            });
        if has_none_choice {
            continue;
        }
        if appearance_slot_defaults_to_none(&slot)
            && !candidates
                .iter()
                .any(|part| selected_ids.contains(part.id.as_str()))
        {
            continue;
        }
        let chosen = candidates
            .iter()
            .find(|part| selected_ids.contains(part.id.as_str()))
            .copied()
            .or_else(|| {
                preferred_default_part_id(&slot)
                    .and_then(|id| candidates.iter().find(|part| part.id == id).copied())
            })
            .or_else(|| candidates.first().copied());
        let Some(chosen) = chosen else {
            continue;
        };
        selected.push(CharacterPortraitLayer {
            id: chosen.id.clone(),
            slot,
            asset: chosen.asset.clone(),
            layer: chosen.layer,
            material_masks: chosen.material_masks.clone(),
        });
    }
    // Head geometry is fixed: always compose the single Narrow base head, but
    // do not expose it as a selectable appearance slot.
    if let Some(head) = parts.iter().find(|part| {
        part.id == "portrait.head_shape.narrow"
            && part.slot == "head_shape"
            && part.selection == crate::content::CharacterPartSelection::Appearance
            && !part.asset.trim().is_empty()
    }) {
        selected.push(CharacterPortraitLayer {
            id: head.id.clone(),
            slot: head.slot.clone(),
            asset: head.asset.clone(),
            layer: head.layer,
            material_masks: head.material_masks.clone(),
        });
    }
    for part in parts.iter().filter(|part| {
        part.selection == crate::content::CharacterPartSelection::Explicit
            && selected_ids.contains(part.id.as_str())
            && !matches!(
                part.id.as_str(),
                "portrait.face.ashen" | "portrait.face.olive" | "portrait.face.pale"
            )
            && !part.id.trim().is_empty()
            && !part.asset.trim().is_empty()
    }) {
        selected.push(CharacterPortraitLayer {
            id: part.id.clone(),
            slot: part.slot.clone(),
            asset: part.asset.clone(),
            layer: part.layer,
            material_masks: part.material_masks.clone(),
        });
    }
    selected.sort_by(|left, right| {
        left.layer
            .cmp(&right.layer)
            .then_with(|| left.slot.cmp(&right.slot))
            .then_with(|| left.id.cmp(&right.id))
    });
    selected
}

fn selectable_player_parts(
    parts: &[CharacterPartContent],
) -> BTreeMap<String, Vec<&CharacterPartContent>> {
    let mut slots = BTreeMap::<String, Vec<&CharacterPartContent>>::new();
    for part in parts.iter().filter(|part| {
        !part.id.trim().is_empty()
            && !part.asset.trim().is_empty()
            && part.requires_tags.is_empty()
            && part.excludes_tags.is_empty()
            && part.selection == crate::content::CharacterPartSelection::Appearance
            && part.slot != "head_shape"
            && part.requires_conditions.is_empty()
            && part.excludes_conditions.is_empty()
    }) {
        slots.entry(part.slot.clone()).or_default().push(part);
    }
    for candidates in slots.values_mut() {
        candidates.sort_by(|left, right| left.id.cmp(&right.id));
    }
    slots
}

/// A selected character layer prepared for spatial composition. The portrait
/// asset remains independent from the optional animated atlas; absent atlases
/// are represented by a generated geometric placeholder colour.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CharacterSpatialLayer {
    pub id: String,
    pub slot: String,
    pub asset: Option<String>,
    pub layer: i32,
    pub placeholder_color: [u8; 4],
    pub spatial_material_colors: BTreeMap<String, Vec<[u8; 3]>>,
}

pub(crate) fn resolve_character_spatial_layers(
    parts: &[CharacterPartContent],
    selected_ids: &[String],
    condition_names: &[String],
) -> Vec<CharacterSpatialLayer> {
    let mut selected = resolve_character_portrait(parts, selected_ids);
    selected.extend(resolve_spatial_appearance(parts, selected_ids));
    selected.extend(resolve_explicit_spatial_parts(parts, selected_ids));
    selected.extend(resolve_condition_overlays(parts, condition_names));
    spatial_layers_from_portrait(parts, selected)
}

pub(crate) fn generate_character_spatial_layers(
    parts: &[CharacterPartContent],
    seed: u64,
    appearance_tags: &[String],
    condition_names: &[String],
) -> Vec<CharacterSpatialLayer> {
    let mut selected = generate_character_portrait(parts, seed, appearance_tags);
    selected.extend(generate_spatial_appearance(
        parts,
        seed ^ 0xD1B5_4A32_D192_ED03,
    ));
    selected.extend(resolve_condition_overlays(parts, condition_names));
    spatial_layers_from_portrait(parts, selected)
}

fn resolve_explicit_spatial_parts(
    parts: &[CharacterPartContent],
    selected_ids: &[String],
) -> Vec<CharacterPortraitLayer> {
    let selected_ids = selected_ids
        .iter()
        .map(String::as_str)
        .collect::<HashSet<_>>();
    parts
        .iter()
        .filter(|part| {
            part.selection == crate::content::CharacterPartSelection::Explicit
                && (part.asset.trim().is_empty() || part.spatial_asset.is_some())
                && selected_ids.contains(part.id.as_str())
        })
        .map(|part| CharacterPortraitLayer {
            id: part.id.clone(),
            slot: part.slot.clone(),
            asset: String::new(),
            layer: part.layer,
            material_masks: BTreeMap::new(),
        })
        .collect()
}

fn selectable_spatial_appearance_parts(
    parts: &[CharacterPartContent],
) -> BTreeMap<String, Vec<&CharacterPartContent>> {
    let mut slots = BTreeMap::<String, Vec<&CharacterPartContent>>::new();
    for part in parts.iter().filter(|part| {
        part.selection == crate::content::CharacterPartSelection::SpatialAppearance
            && !part.id.trim().is_empty()
            && part.asset.trim().is_empty()
            && part.weight > 0
            && part.requires_tags.is_empty()
            && part.excludes_tags.is_empty()
            && part.requires_conditions.is_empty()
            && part.excludes_conditions.is_empty()
    }) {
        slots.entry(part.slot.clone()).or_default().push(part);
    }
    for candidates in slots.values_mut() {
        candidates.sort_by(|left, right| left.id.cmp(&right.id));
    }
    slots
}

fn resolve_spatial_appearance(
    parts: &[CharacterPartContent],
    selected_ids: &[String],
) -> Vec<CharacterPortraitLayer> {
    let selected_ids = selected_ids
        .iter()
        .map(String::as_str)
        .collect::<HashSet<_>>();
    selectable_spatial_appearance_parts(parts)
        .into_iter()
        .filter_map(|(slot, candidates)| {
            let chosen = candidates
                .iter()
                .find(|part| selected_ids.contains(part.id.as_str()))
                .copied()
                .or_else(|| candidates.first().copied())?;
            Some(CharacterPortraitLayer {
                id: chosen.id.clone(),
                slot,
                asset: String::new(),
                layer: chosen.layer,
                material_masks: BTreeMap::new(),
            })
        })
        .collect()
}

fn generate_spatial_appearance(
    parts: &[CharacterPartContent],
    seed: u64,
) -> Vec<CharacterPortraitLayer> {
    let mut rng = DeterministicRng::new(seed);
    selectable_spatial_appearance_parts(parts)
        .into_iter()
        .filter_map(|(slot, candidates)| {
            let total_weight = candidates.iter().fold(0_u64, |total, part| {
                total.saturating_add(u64::from(part.weight))
            });
            if total_weight == 0 {
                return None;
            }
            let mut draw = rng.next_u64() % total_weight;
            for candidate in &candidates {
                let weight = u64::from(candidate.weight);
                if draw < weight {
                    return Some(CharacterPortraitLayer {
                        id: candidate.id.clone(),
                        slot,
                        asset: String::new(),
                        layer: candidate.layer,
                        material_masks: BTreeMap::new(),
                    });
                }
                draw -= weight;
            }
            None
        })
        .collect()
}

fn resolve_condition_overlays(
    parts: &[CharacterPartContent],
    condition_names: &[String],
) -> Vec<CharacterPortraitLayer> {
    let conditions = condition_names
        .iter()
        .map(String::as_str)
        .collect::<HashSet<_>>();
    let mut overlays = BTreeMap::<String, CharacterPortraitLayer>::new();
    let mut candidates = parts
        .iter()
        .filter(|part| {
            part.selection == crate::content::CharacterPartSelection::Condition
                && (!part.requires_conditions.is_empty() || !part.excludes_conditions.is_empty())
                && part.weight > 0
                && !part.id.trim().is_empty()
                && !part.asset.trim().is_empty()
                && part.requires_tags.is_empty()
                && part.excludes_tags.is_empty()
                && part
                    .requires_conditions
                    .iter()
                    .all(|condition| conditions.contains(condition.as_str()))
                && part
                    .excludes_conditions
                    .iter()
                    .all(|condition| !conditions.contains(condition.as_str()))
        })
        .collect::<Vec<_>>();
    candidates.sort_by(|left, right| {
        left.layer
            .cmp(&right.layer)
            .then_with(|| left.slot.cmp(&right.slot))
            .then_with(|| left.id.cmp(&right.id))
    });
    for part in candidates {
        overlays
            .entry(part.slot.clone())
            .or_insert_with(|| CharacterPortraitLayer {
                id: part.id.clone(),
                slot: part.slot.clone(),
                asset: part.asset.clone(),
                layer: part.layer,
                material_masks: part.material_masks.clone(),
            });
    }
    let mut overlays = overlays.into_values().collect::<Vec<_>>();
    overlays.sort_by(|left, right| {
        left.layer
            .cmp(&right.layer)
            .then_with(|| left.slot.cmp(&right.slot))
            .then_with(|| left.id.cmp(&right.id))
    });
    overlays
}

fn spatial_layers_from_portrait(
    parts: &[CharacterPartContent],
    selected: Vec<CharacterPortraitLayer>,
) -> Vec<CharacterSpatialLayer> {
    let by_id = parts
        .iter()
        .map(|part| (part.id.as_str(), part))
        .collect::<std::collections::HashMap<_, _>>();
    let mut layers = selected
        .into_iter()
        .filter_map(|layer| {
            let part = by_id.get(layer.id.as_str())?;
            // Facial detail layers are portrait-only until matching directional
            // artwork exists. Rendering their generic placeholders as body blocks
            // obscures the spatial face rather than representing those details.
            if part.spatial_asset.is_none()
                && matches!(
                    part.slot.as_str(),
                    "eyes" | "eyebrows" | "mouth" | "facial_hair" | "scars" | "age"
                )
            {
                return None;
            }
            Some(CharacterSpatialLayer {
                id: layer.id,
                slot: layer.slot,
                asset: part.spatial_asset.clone(),
                layer: layer.layer,
                placeholder_color: part
                    .spatial_placeholder_color
                    .unwrap_or_else(|| spatial_placeholder_color(&part.slot)),
                spatial_material_colors: part.spatial_material_colors.clone(),
            })
        })
        .collect::<Vec<_>>();
    layers.sort_by(|left, right| {
        left.layer
            .cmp(&right.layer)
            .then_with(|| left.slot.cmp(&right.slot))
            .then_with(|| left.id.cmp(&right.id))
    });
    layers
}

pub(crate) fn spatial_placeholder_color(slot: &str) -> [u8; 4] {
    match slot.to_ascii_lowercase().as_str() {
        "body" | "torso" => [78, 86, 96, 255],
        "arms" | "legs" => [166, 119, 91, 255],
        "face" | "skin" | "head" | "head_shape" => [166, 119, 91, 255],
        "hair" => [42, 39, 39, 255],
        "headgear" | "armour" => [93, 101, 111, 255],
        "accessory" | "cloak" => [105, 48, 48, 255],
        "weapon" | "shield" | "equipment" => [147, 139, 119, 255],
        value if value.starts_with("condition") || value.starts_with("injury") => {
            [142, 62, 55, 255]
        }
        _ => [105, 105, 105, 255],
    }
}

pub(crate) fn character_spatial_part_ids(
    appearance_part_ids: &[String],
    equipped_items: &[EquippedItem],
) -> Vec<String> {
    let mut part_ids = appearance_part_ids.to_vec();
    for equipped in equipped_items {
        part_ids.extend(equipped.character_part_ids.iter().cloned());
    }
    part_ids.sort();
    part_ids.dedup();
    part_ids
}

/// Capture only stable identifiers and semantic fallback metadata. Resolved asset
/// references and renderer-owned objects are deliberately not written to saves.
pub(crate) fn snapshot_character_appearance(
    parts: &[CharacterPartContent],
    appearance_part_ids: &[String],
    equipped_items: &[EquippedItem],
    condition_names: &[String],
    material_colors: &BTreeMap<String, [u8; 3]>,
) -> CharacterAppearanceSnapshot {
    let part_ids = character_spatial_part_ids(appearance_part_ids, equipped_items);
    let layers = resolve_character_spatial_layers(parts, &part_ids, condition_names)
        .into_iter()
        .map(|layer| CharacterAppearanceLayerSnapshot {
            id: layer.id,
            slot: layer.slot,
            layer: layer.layer,
            placeholder_color: layer.placeholder_color,
        })
        .collect();
    CharacterAppearanceSnapshot {
        part_ids,
        condition_names: condition_names.to_vec(),
        layers,
        material_colors: material_colors.clone(),
    }
}

/// Resolve current assets by stable ID, but retain a saved geometric placeholder
/// whenever a former layer is no longer present in the active content snapshot.
pub(crate) fn resolve_character_spatial_snapshot_layers(
    parts: &[CharacterPartContent],
    snapshot: &CharacterAppearanceSnapshot,
) -> Vec<CharacterSpatialLayer> {
    let mut layers = snapshot
        .layers
        .iter()
        .map(|saved| {
            let current_part = parts.iter().find(|part| part.id == saved.id);
            CharacterSpatialLayer {
                id: saved.id.clone(),
                slot: saved.slot.clone(),
                asset: current_part.and_then(|part| part.spatial_asset.clone()),
                layer: saved.layer,
                placeholder_color: saved.placeholder_color,
                spatial_material_colors: current_part
                    .map(|part| part.spatial_material_colors.clone())
                    .unwrap_or_default(),
            })
        .collect::<Vec<_>>();
    layers.sort_by(|left, right| {
        left.layer
            .cmp(&right.layer)
            .then_with(|| left.slot.cmp(&right.slot))
            .then_with(|| left.id.cmp(&right.id))
    });
    layers
}

pub(crate) fn actor_appearance_seed(world_seed: u64, actor_id: u64) -> u64 {
    let mixed = world_seed ^ actor_id.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xA076_1D64_78BD_642F;
    DeterministicRng::new(mixed).next_u64()
}

/// Select zero or one compatible part per slot through weighted, deterministic selection.
pub(crate) fn generate_character_portrait(
    parts: &[CharacterPartContent],
    seed: u64,
    appearance_tags: &[String],
) -> Vec<CharacterPortraitLayer> {
    let tags = appearance_tags
        .iter()
        .map(String::as_str)
        .collect::<HashSet<_>>();
    let mut slots: BTreeMap<String, Vec<&CharacterPartContent>> = BTreeMap::new();

    for part in parts {
        if part.weight == 0
            || part.id.trim().is_empty()
            || part.asset.trim().is_empty()
            || part.selection != crate::content::CharacterPartSelection::Appearance
            || !part.requires_conditions.is_empty()
            || !part.excludes_conditions.is_empty()
        {
            continue;
        }
        slots.entry(part.slot.clone()).or_default().push(part);
    }

    let mut rng = DeterministicRng::new(seed);
    let mut selected = Vec::new();
    for (slot, mut candidates) in slots {
        candidates.retain(|part| {
            part.requires_tags
                .iter()
                .all(|tag| tags.contains(tag.as_str()))
                && part
                    .excludes_tags
                    .iter()
                    .all(|tag| !tags.contains(tag.as_str()))
        });
        candidates.sort_by(|left, right| left.id.cmp(&right.id));
        let total_weight = candidates
            .iter()
            .map(|part| u64::from(part.weight))
            .sum::<u64>();
        if total_weight == 0 {
            continue;
        }
        // One additional unit of weight represents choosing no layer. This is
        // deterministic per actor seed and only applies to the optional slots.
        let none_weight = appearance_slot_none_weight(&slot);
        let selection_weight = total_weight + none_weight;
        let mut draw = rng.next_u64() % selection_weight;
        if draw >= total_weight {
            continue;
        }
        let mut chosen = candidates[0];
        for candidate in candidates {
            let weight = u64::from(candidate.weight);
            if draw < weight {
                chosen = candidate;
                break;
            }
            draw -= weight;
        }
        selected.push(CharacterPortraitLayer {
            id: chosen.id.clone(),
            slot,
            asset: chosen.asset.clone(),
            layer: chosen.layer,
            material_masks: chosen.material_masks.clone(),
        });
    }

    selected.sort_by(|left, right| {
        left.layer
            .cmp(&right.layer)
            .then_with(|| left.slot.cmp(&right.slot))
            .then_with(|| left.id.cmp(&right.id))
    });
    selected
}

#[cfg(test)]
#[path = "../tests/unit/character_appearance.rs"]
mod tests;
