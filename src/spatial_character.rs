//! Renderer-neutral animated character layer composition and placeholder geometry.
//!
//! This module owns pixel composition only. It has no Bevy, filesystem, gameplay,
//! or persistence dependencies; callers resolve assets and cache the resulting atlas.

use std::collections::HashMap;
use std::hash::Hash;

/// A fixed-capacity least-recently-used cache.
///
/// A monotonic access stamp avoids duplicating potentially large keys in a
/// secondary queue. The bounded entry set is scanned only when an insertion
/// must evict an item.
pub(crate) struct BoundedLruCache<K, V> {
    capacity: usize,
    access_stamp: u64,
    entries: HashMap<K, (V, u64)>,
}

impl<K, V> BoundedLruCache<K, V>
where
    K: Eq + Hash + Clone,
{
    pub(crate) fn new(capacity: usize) -> Self {
        Self {
            capacity,
            access_stamp: 0,
            entries: HashMap::with_capacity(capacity),
        }
    }

    fn next_access_stamp(&mut self) -> u64 {
        self.access_stamp = self.access_stamp.saturating_add(1);
        self.access_stamp
    }

    pub(crate) fn get(&mut self, key: &K) -> Option<&V> {
        if !self.entries.contains_key(key) {
            return None;
        }

        let stamp = self.next_access_stamp();
        let (value, last_used) = self.entries.get_mut(key)?;
        *last_used = stamp;
        Some(value)
    }

    /// Return the removed value and whether it was evicted for capacity.
    pub(crate) fn insert(&mut self, key: K, value: V) -> (Option<V>, bool) {
        if self.capacity == 0 {
            return (None, false);
        }

        let stamp = self.next_access_stamp();
        if let Some((cached, last_used)) = self.entries.get_mut(&key) {
            *last_used = stamp;
            return (Some(std::mem::replace(cached, value)), false);
        }

        let evicted = if self.entries.len() >= self.capacity {
            let mut oldest: Option<(K, u64)> = None;
            for (candidate, (_, last_used)) in &self.entries {
                let replace_oldest = match &oldest {
                    Some((_, oldest_stamp)) => last_used < oldest_stamp,
                    None => true,
                };
                if replace_oldest {
                    oldest = Some((candidate.clone(), *last_used));
                }
            }
            oldest.and_then(|(oldest_key, _)| {
                self.entries.remove(&oldest_key).map(|(removed, _)| removed)
            })
        } else {
            None
        };

        self.entries.insert(key, (value, stamp));
        debug_assert!(self.entries.len() <= self.capacity);
        let was_evicted = evicted.is_some();
        (evicted, was_evicted)
    }

    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }

    pub(crate) fn capacity(&self) -> usize {
        self.capacity
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RgbaLayer {
    pub id: String,
    pub slot: String,
    pub layer: i32,
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// Extract one row-major RGBA frame from a tightly packed atlas.
pub(crate) fn extract_rgba_atlas_frame(
    sheet_width: u32,
    sheet_height: u32,
    frame_width: u32,
    frame_height: u32,
    columns: u32,
    frame_index: usize,
    pixels: &[u8],
) -> Option<Vec<u8>> {
    if sheet_width == 0
        || sheet_height == 0
        || frame_width == 0
        || frame_height == 0
        || columns == 0
        || frame_width.checked_mul(columns)? != sheet_width
        || !sheet_height.is_multiple_of(frame_height)
    {
        return None;
    }
    let rows = sheet_height / frame_height;
    if frame_index >= columns.checked_mul(rows)? as usize {
        return None;
    }
    let expected_bytes = sheet_width.checked_mul(sheet_height)?.checked_mul(4)? as usize;
    if pixels.len() != expected_bytes {
        return None;
    }

    let frame_x = (frame_index as u32 % columns) * frame_width;
    let frame_y = (frame_index as u32 / columns) * frame_height;
    let row_bytes = frame_width.checked_mul(4)? as usize;
    let mut frame = Vec::with_capacity(row_bytes * frame_height as usize);
    for row in 0..frame_height {
        let start = (((frame_y + row) * sheet_width + frame_x) * 4) as usize;
        frame.extend_from_slice(&pixels[start..start + row_bytes]);
    }
    Some(frame)
}

/// Composite aligned straight-alpha RGBA layers in deterministic draw order.
pub(crate) fn compose_rgba_layers(
    width: u32,
    height: u32,
    mut layers: Vec<RgbaLayer>,
) -> Result<Vec<u8>, String> {
    if width == 0 || height == 0 {
        return Err("character atlas dimensions must be non-zero".to_string());
    }
    let pixel_count = width
        .checked_mul(height)
        .and_then(|count| count.checked_mul(4))
        .ok_or_else(|| "character atlas dimensions overflow".to_string())?
        as usize;
    for layer in &layers {
        if layer.width != width || layer.height != height {
            return Err(format!(
                "character layer {} is {}x{}, expected {}x{}",
                layer.id, layer.width, layer.height, width, height
            ));
        }
        if layer.pixels.len() != pixel_count {
            return Err(format!(
                "character layer {} has {} RGBA bytes, expected {}",
                layer.id,
                layer.pixels.len(),
                pixel_count
            ));
        }
    }

    layers.sort_by(|left, right| {
        left.layer
            .cmp(&right.layer)
            .then_with(|| left.slot.cmp(&right.slot))
            .then_with(|| left.id.cmp(&right.id))
    });

    let mut output = vec![0; pixel_count];
    for layer in layers {
        let (destination_pixels, _) = output.as_chunks_mut::<4>();
        let (source_pixels, _) = layer.pixels.as_chunks::<4>();
        for (destination, source) in destination_pixels.iter_mut().zip(source_pixels.iter()) {
            let source_alpha = u32::from(source[3]);
            if source_alpha == 0 {
                continue;
            }
            if source_alpha == 255 {
                destination.copy_from_slice(source);
                continue;
            }

            let destination_alpha = u32::from(destination[3]);
            let inverse_source_alpha = 255 - source_alpha;
            let output_alpha = source_alpha + destination_alpha * inverse_source_alpha / 255;
            if output_alpha == 0 {
                continue;
            }
            for channel in 0..3 {
                let source_premultiplied = u32::from(source[channel]) * source_alpha;
                let destination_premultiplied =
                    u32::from(destination[channel]) * destination_alpha * inverse_source_alpha
                        / 255;
                destination[channel] = ((source_premultiplied + destination_premultiplied)
                    / output_alpha)
                    .min(255) as u8;
            }
            destination[3] = output_alpha.min(255) as u8;
        }
    }
    Ok(output)
}

/// Use an authored RGBA layer when it matches the shared atlas byte contract;
/// otherwise generate the same slot's geometric placeholder.
#[allow(clippy::too_many_arguments)]
pub(crate) fn recolour_spatial_materials(
    pixels: &mut [u8],
    sources: &std::collections::BTreeMap<String, Vec<[u8; 3]>>,
    selected: &std::collections::BTreeMap<String, [u8; 3]>,
) {
    for (material, source_colors) in sources {
        let target = crate::character_appearance::normalize_material_colour(
            material,
            selected
                .get(material)
                .copied()
                .unwrap_or_else(|| crate::character_appearance::default_material_colour(material)),
        );
        let reference_luminance = source_colors
            .iter()
            .map(|source| {
                (u32::from(source[0]) * 54
                    + u32::from(source[1]) * 183
                    + u32::from(source[2]) * 19)
                    / 256
            })
            .sum::<u32>()
            .checked_div(source_colors.len().max(1) as u32)
            .unwrap_or(1)
            .max(1);
        for pixel in pixels.chunks_exact_mut(4) {
            if pixel[3] == 0
                || !source_colors
                    .iter()
                    .any(|source| *source == [pixel[0], pixel[1], pixel[2]])
            {
                continue;
            }
            let luminance = (u32::from(pixel[0]) * 54
                + u32::from(pixel[1]) * 183
                + u32::from(pixel[2]) * 19)
                / 256;
            let highlight = luminance.saturating_sub(160).min(95) * 35 / 95;
            for channel in 0..3 {
                let original = u32::from(pixel[channel]);
                let shaded = (u32::from(target[channel]) * luminance / reference_luminance)
                    .min(255);
                pixel[channel] =
                    ((shaded * (100 - highlight) + original * highlight) / 100) as u8;
            }
        }
    }
}

pub(crate) fn authored_or_placeholder_layer_pixels(
    width: u32,
    height: u32,
    frame_width: u32,
    frame_height: u32,
    columns: u32,
    rows: u32,
    slot: &str,
    color: [u8; 4],
    authored_pixels: Option<Vec<u8>>,
) -> Result<Vec<u8>, String> {
    let expected_bytes = width
        .checked_mul(height)
        .and_then(|count| count.checked_mul(4))
        .ok_or_else(|| "character layer dimensions overflow".to_string())?
        as usize;
    if let Some(pixels) = authored_pixels.filter(|pixels| pixels.len() == expected_bytes) {
        return Ok(pixels);
    }
    let placeholder =
        placeholder_layer_atlas(frame_width, frame_height, columns, rows, slot, color)?;
    if placeholder.width != width || placeholder.height != height {
        return Err(format!(
            "placeholder layer is {}x{}, expected {}x{}",
            placeholder.width, placeholder.height, width, height
        ));
    }
    Ok(placeholder.pixels)
}

/// Generate a clearly provisional geometric layer aligned to the shared
/// directional atlas. The same contract works before any authored layer art exists.
pub(crate) fn placeholder_layer_atlas(
    frame_width: u32,
    frame_height: u32,
    columns: u32,
    rows: u32,
    slot: &str,
    color: [u8; 4],
) -> Result<RgbaLayer, String> {
    if frame_width == 0 || frame_height == 0 || columns == 0 || rows == 0 {
        return Err("placeholder atlas dimensions must be non-zero".to_string());
    }
    let width = frame_width
        .checked_mul(columns)
        .ok_or_else(|| "placeholder atlas width overflows".to_string())?;
    let height = frame_height
        .checked_mul(rows)
        .ok_or_else(|| "placeholder atlas height overflows".to_string())?;
    let byte_count = width
        .checked_mul(height)
        .and_then(|count| count.checked_mul(4))
        .ok_or_else(|| "placeholder atlas byte count overflows".to_string())?
        as usize;
    let mut pixels = vec![0; byte_count];

    for row in 0..rows {
        for column in 0..columns {
            let frame_x = column * frame_width;
            let frame_y = row * frame_height;
            draw_placeholder_shape(
                &mut pixels,
                width,
                frame_width,
                frame_height,
                frame_x,
                frame_y,
                row % 2 == 1,
                column,
                slot,
                color,
            );
        }
    }

    Ok(RgbaLayer {
        id: format!("__placeholder__:{slot}"),
        slot: slot.to_string(),
        layer: 0,
        width,
        height,
        pixels,
    })
}

#[allow(clippy::too_many_arguments)]
fn draw_placeholder_shape(
    pixels: &mut [u8],
    atlas_width: u32,
    frame_width: u32,
    frame_height: u32,
    frame_x: u32,
    frame_y: u32,
    walking: bool,
    frame: u32,
    slot: &str,
    color: [u8; 4],
) {
    let mut rect = |left: u32, top: u32, right: u32, bottom: u32| {
        let left = left.min(frame_width);
        let right = right.min(frame_width);
        let top = top.min(frame_height);
        let bottom = bottom.min(frame_height);
        for y in top..bottom {
            for x in left..right {
                let offset = (((frame_y + y) * atlas_width + frame_x + x) * 4) as usize;
                pixels[offset..offset + 4].copy_from_slice(&color);
            }
        }
    };

    match slot.to_ascii_lowercase().as_str() {
        "body" | "torso" => rect(11, 19, 21, 36),
        "armour" => rect(11, 19, 21, 36),
        "face" | "skin" | "head" | "head_shape" => {
            rect(13, 8, 19, 10);
            rect(11, 10, 21, 17);
            rect(13, 17, 19, 19);
        }
        "hair" => {
            rect(11, 6, 21, 10);
            rect(10, 9, 13, 16);
            rect(19, 9, 22, 16);
        }
        "headgear" => {
            rect(10, 5, 22, 9);
            rect(12, 3, 20, 7);
        }
        "accessory" => {
            rect(10, 19, 22, 22);
            rect(18, 21, 21, 29);
        }
        "arms" | "gloves" => {
            let shift = if walking && frame.is_multiple_of(2) {
                1
            } else {
                0
            };
            rect(7 + shift, 21, 11 + shift, 34);
            rect(21 - shift, 21, 25 - shift, 34);
        }
        "legs" => {
            let step = if walking && frame.is_multiple_of(2) {
                1
            } else {
                0
            };
            rect(12 - step, 34, 16 - step, 46);
            rect(17 + step, 34, 21 + step, 46);
        }
        "boots" => {
            rect(11, 43, 16, 47);
            rect(17, 43, 22, 47);
        }
        "cloak" => {
            rect(9, 18, 23, 37);
            rect(11, 36, 21, 43);
        }
        "weapon" => rect(24, 17, 26, 39),
        "shield" => rect(5, 22, 10, 35),
        value if value.starts_with("condition") || value.starts_with("injury") => {
            rect(18, 23, 20, 26);
            rect(13, 30, 15, 32);
        }
        _ => rect(12, 20, 20, 36),
    }
}

#[cfg(test)]
#[path = "../tests/unit/spatial_character.rs"]
mod tests;
