#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 right-ward
# SPDX-License-Identifier: BUSL-1.1

"""Build, recolour, and compose layered Irondahl character assets.

Requires Pillow: python -m pip install Pillow
All operations are deterministic and preserve transparent RGBA source artwork.
"""
from __future__ import annotations
import argparse
import json
from pathlib import Path
from PIL import Image, ImageChops


def load_manifest(path: Path) -> dict:
    data = json.loads(path.read_text(encoding="utf-8"))
    if data.get("schema_version") != 1:
        raise ValueError("unsupported character asset manifest schema")
    return data


def extract_grid(source: Path, output: Path, columns: int, rows: int,
                 names: list[str] | None = None, padding: int = 2) -> list[dict]:
    image = Image.open(source).convert("RGBA")
    if columns < 1 or rows < 1:
        raise ValueError("grid dimensions must be positive")
    output.mkdir(parents=True, exist_ok=True)
    entries = []
    for y in range(rows):
        for x in range(columns):
            x0, x1 = round(image.width * x / columns), round(image.width * (x + 1) / columns)
            y0, y1 = round(image.height * y / rows), round(image.height * (y + 1) / rows)
            cell_w, cell_h = x1 - x0, y1 - y0
            crop = image.crop((x0, y0, x1, y1))
            bounds = crop.getchannel("A").getbbox()
            if bounds:
                left, top, right, bottom = bounds
                bounds = (max(0, left-padding), max(0, top-padding),
                          min(cell_w, right+padding), min(cell_h, bottom+padding))
                crop = crop.crop(bounds)
            name = names[y * columns + x] if names and y * columns + x < len(names) else f"frame_{y*columns+x:02d}"
            filename = f"{name}.png"
            crop.save(output / filename, optimize=True)
            entries.append({"id": name, "file": filename, "grid_cell": [x, y],
                            "source_cell_size": [cell_w, cell_h],
                            "extracted_size": list(crop.size),
                            "alpha_bbox": list(bounds) if bounds else None})
    return entries


def recolour_luminance(source: Image.Image, colour: tuple[int, int, int],
                       strength: float = 1.0, preserve_highlights: float = 0.35) -> Image.Image:
    """Tint a material while retaining source value structure, highlights, and alpha."""
    if not 0 <= strength <= 1 or not 0 <= preserve_highlights <= 1:
        raise ValueError("strength and preserve_highlights must be in [0, 1]")
    rgba = source.convert("RGBA")
    original = rgba.convert("RGB")
    luminance = original.convert("L")
    target = Image.new("RGB", rgba.size, colour)
    shaded = ImageChops.multiply(
        target, Image.merge("RGB", (luminance, luminance, luminance))
    )
    tinted = Image.blend(original, shaded, strength)
    highlight_mask = luminance.point(
        lambda value: round(max(0, (value - 160) / 95) * preserve_highlights * 255)
    )
    tinted = Image.composite(original, tinted, highlight_mask)
    tinted.putalpha(rgba.getchannel("A"))
    return tinted


def apply_mask(source: Image.Image, mask: Image.Image,
               colour: tuple[int, int, int], strength: float = 1.0,
               preserve_highlights: float = 0.35) -> Image.Image:
    """Recolour only mask-covered pixels without changing source transparency."""
    rgba = source.convert("RGBA")
    if mask.size != rgba.size:
        raise ValueError("material mask dimensions must match source image")
    if not 0 <= strength <= 1:
        raise ValueError("strength must be in [0, 1]")
    tinted = recolour_luminance(rgba, colour, 1.0, preserve_highlights)
    coverage = ImageChops.multiply(
        mask.convert("L"), Image.new("L", rgba.size, round(strength * 255))
    )
    rgb = Image.composite(tinted.convert("RGB"), rgba.convert("RGB"), coverage)
    rgb.putalpha(rgba.getchannel("A"))
    return rgb


def _safe_asset_path(root: Path, relative: str) -> Path:
    candidate = (root / relative).resolve()
    base = root.resolve()
    if candidate != base and base not in candidate.parents:
        raise ValueError(f"asset path escapes the asset root: {relative}")
    if not candidate.is_file():
        raise ValueError(f"asset file does not exist: {relative}")
    return candidate


def validate_manifest(manifest: dict, root: Path,
                      palette: dict[str, list[int]] | None = None) -> list[str]:
    """Validate stable IDs, slot definitions, source images, masks, and palette."""
    errors: list[str] = []
    canvas = manifest.get("canvas_size")
    if not isinstance(canvas, list) or len(canvas) != 2 or any(
        not isinstance(value, int) or value <= 0 for value in canvas
    ):
        errors.append("canvas_size must contain positive integer width and height")
    parts = manifest.get("parts")
    if not isinstance(parts, list) or not parts:
        return errors + ["parts must be a non-empty array"]
    seen_ids: set[str] = set()
    for index, part in enumerate(parts):
        prefix = f"parts[{index}]"
        if not isinstance(part, dict):
            errors.append(f"{prefix} must be an object")
            continue
        part_id, slot, asset = part.get("id"), part.get("slot"), part.get("asset")
        if not isinstance(part_id, str) or not part_id.strip():
            errors.append(f"{prefix}.id must be a non-empty string")
        elif part_id in seen_ids:
            errors.append(f"duplicate part id: {part_id}")
        else:
            seen_ids.add(part_id)
        if not isinstance(slot, str) or not slot.strip():
            errors.append(f"{prefix}.slot must be a non-empty string")
        if not isinstance(asset, str) or not asset:
            errors.append(f"{prefix}.asset must be a non-empty path")
            continue
        try:
            image_path = _safe_asset_path(root, asset)
            with Image.open(image_path) as image:
                image_size = image.size
            declared_size = part.get("canvas_size")
            if declared_size is not None and list(image_size) != declared_size:
                errors.append(f"{part_id}: image size {image_size} does not match canvas_size {declared_size}")
            material_masks = part.get("material_masks")
            if material_masks is not None:
                if not isinstance(material_masks, dict) or not material_masks:
                    errors.append(f"{part_id}: material_masks must be a non-empty object")
                else:
                    for material, mask_path in material_masks.items():
                        if not isinstance(material, str) or not material.strip() or not isinstance(mask_path, str):
                            errors.append(f"{part_id}: material mask entries need a material ID and path")
                            continue
                        try:
                            with Image.open(_safe_asset_path(root, mask_path)) as mask:
                                if mask.size != image_size:
                                    errors.append(f"{part_id}: {material} mask size {mask.size} does not match image size {image_size}")
                        except (OSError, ValueError) as exc:
                            errors.append(f"{part_id}: {material} mask: {exc}")
            else:
                mask_path = part.get("colour_mask")
                if mask_path:
                    with Image.open(_safe_asset_path(root, mask_path)) as mask:
                        if mask.size != image_size:
                            errors.append(f"{part_id}: mask size {mask.size} does not match image size {image_size}")
        except (OSError, ValueError) as exc:
            errors.append(f"{part_id or prefix}: {exc}")
    if palette:
        for material, colour in palette.items():
            if not isinstance(colour, list) or len(colour) != 3 or any(
                not isinstance(channel, int) or not 0 <= channel <= 255 for channel in colour
            ):
                errors.append(f"palette material {material} must be an RGB array of three 0..255 integers")
    return errors


def compose_layers(manifest: dict, root: Path, selections: dict[str, str],
                   output: Path, palette: dict[str, list[int]] | None = None) -> None:
    errors = validate_manifest(manifest, root, palette)
    if errors:
        raise ValueError("invalid character manifest:\n- " + "\n- ".join(errors))
    result = Image.new("RGBA", tuple(manifest["canvas_size"]), (0, 0, 0, 0))
    parts = {part["id"]: part for part in manifest["parts"]}
    selected = []
    for slot, part_id in selections.items():
        if part_id not in parts:
            raise ValueError(f"unknown part id: {part_id}")
        part = parts[part_id]
        if part["slot"] != slot:
            raise ValueError(f"part {part_id} belongs to {part['slot']}, not {slot}")
        selected.append(part)
    if len({part["slot"] for part in selected}) != len(selected):
        raise ValueError("only one part may be selected per slot")
    for part in sorted(selected, key=lambda item: (item.get("layer", 0), item["slot"], item["id"])):
        layer = Image.open(_safe_asset_path(root, part["asset"])).convert("RGBA")
        material_masks = part.get("material_masks")
        if palette and isinstance(material_masks, dict):
            for material, mask_path in sorted(material_masks.items()):
                if material not in palette:
                    continue
                mask = Image.open(_safe_asset_path(root, mask_path)).convert("L")
                layer = apply_mask(layer, mask, tuple(palette[material]))
        else:
            # Read v1 single-material manifests while new manifests use per-part masks.
            material = part.get("material")
            if palette and material in palette:
                colour = tuple(palette[material])
                mask_path = part.get("colour_mask")
                if mask_path:
                    mask = Image.open(_safe_asset_path(root, mask_path)).convert("L")
                    layer = apply_mask(layer, mask, colour)
                else:
                    layer = recolour_luminance(layer, colour)
        result.alpha_composite(layer, tuple(part.get("anchor", [0, 0])))
    output.parent.mkdir(parents=True, exist_ok=True)
    result.save(output, optimize=True)

def export_runtime_content(manifest: dict, root: Path, output: Path,
                          asset_prefix: str = "characters",
                          mod_id: str | None = None) -> None:
    """Export the workbench manifest as runtime CharacterPartContent JSON."""
    prefix = Path(asset_prefix)
    if prefix.is_absolute() or any(piece in ("", ".", "..") for piece in prefix.parts):
        raise ValueError("asset prefix must be a safe relative path")
    if mod_id and ("/" in mod_id or "\\" in mod_id or mod_id in (".", "..")):
        raise ValueError("mod ID must be a single path-safe identifier")

    def reference(relative: str) -> str:
        path = (prefix / Path(relative)).as_posix()
        return f"mod:{mod_id}/{path}" if mod_id else path

    entries = []
    for part in manifest["parts"]:
        mask_definitions = part.get("material_masks")
        if mask_definitions is None and part.get("material") and part.get("colour_mask"):
            mask_definitions = {part["material"]: part["colour_mask"]}
        entry = {
            "id": part["id"],
            "slot": part["slot"],
            "selection": part.get("selection", "appearance"),
            "asset": reference(part["asset"]),
            "weight": part.get("weight", 1),
            "layer": part.get("layer", 0),
            "material_masks": {
                material: reference(mask_path)
                for material, mask_path in sorted((mask_definitions or {}).items())
            },
        }
        for field in (
            "spatial_asset", "spatial_placeholder_color", "requires_tags",
            "excludes_tags", "requires_conditions", "excludes_conditions",
        ):
            if field in part:
                value = part[field]
                if field == "spatial_asset" and value:
                    value = reference(value)
                entry[field] = value
        entries.append(entry)

    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(
        json.dumps({"character_parts": entries}, indent=2) + "\n",
        encoding="utf-8",
    )


def parse_colour(value: str) -> tuple[int, int, int]:
    value = value.lstrip("#")
    if len(value) != 6:
        raise argparse.ArgumentTypeError("colour must be #RRGGBB")
    try:
        return tuple(int(value[i:i+2], 16) for i in (0, 2, 4))
    except ValueError as exc:
        raise argparse.ArgumentTypeError("invalid hex colour") from exc


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    extract = sub.add_parser("extract-grid")
    extract.add_argument("source", type=Path)
    extract.add_argument("output", type=Path)
    extract.add_argument("--columns", type=int, required=True)
    extract.add_argument("--rows", type=int, required=True)
    extract.add_argument("--names", nargs="*")
    extract.add_argument("--padding", type=int, default=2)

    tint = sub.add_parser("recolour")
    tint.add_argument("source", type=Path)
    tint.add_argument("output", type=Path)
    tint.add_argument("--colour", type=parse_colour, required=True)
    tint.add_argument("--strength", type=float, default=1.0)
    tint.add_argument("--preserve-highlights", type=float, default=0.35)

    validate = sub.add_parser("validate")
    validate.add_argument("manifest", type=Path)
    validate.add_argument("root", type=Path)
    validate.add_argument("--palette", type=Path)

    compose = sub.add_parser("compose")
    compose.add_argument("manifest", type=Path)
    compose.add_argument("root", type=Path)
    compose.add_argument("output", type=Path)
    compose.add_argument("--select", action="append", default=[])
    compose.add_argument("--palette", type=Path)

    export = sub.add_parser("export-content")
    export.add_argument("manifest", type=Path)
    export.add_argument("root", type=Path)
    export.add_argument("output", type=Path)
    export.add_argument("--asset-prefix", default="characters")
    export.add_argument("--mod-id")
    export.add_argument("--palette", type=Path)

    args = parser.parse_args()
    if args.command == "extract-grid":
        entries = extract_grid(args.source, args.output, args.columns, args.rows,
                               args.names, args.padding)
        (args.output / "extraction.json").write_text(
            json.dumps(entries, indent=2), encoding="utf-8"
        )
    elif args.command == "recolour":
        recolour_luminance(Image.open(args.source), args.colour, args.strength,
                           args.preserve_highlights).save(args.output, optimize=True)
    else:
        manifest = load_manifest(args.manifest)
        palette = json.loads(args.palette.read_text(encoding="utf-8")) if args.palette else None
        if palette and "materials" in palette:
            palette = palette["materials"]
        if args.command == "validate":
            errors = validate_manifest(manifest, args.root, palette)
            if errors:
                parser.error("\n".join(errors))
            print(f"Validated {len(manifest['parts'])} character parts.")
        elif args.command == "export-content":
            errors = validate_manifest(manifest, args.root, palette)
            if errors:
                parser.error("\n".join(errors))
            export_runtime_content(manifest, args.root, args.output, args.asset_prefix, args.mod_id)
            print(f"Exported {len(manifest['parts'])} runtime character parts to {args.output}.")
        else:
            selections = {}
            for item in args.select:
                if "=" not in item:
                    parser.error(f"selection must use slot=part_id: {item}")
                slot, part_id = item.split("=", 1)
                if slot in selections:
                    parser.error(f"duplicate selected slot: {slot}")
                selections[slot] = part_id
            compose_layers(manifest, args.root, selections, args.output, palette)


if __name__ == "__main__":
    main()
