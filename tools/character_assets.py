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
    """Tint RGB while retaining source luminance and alpha."""
    if not 0 <= strength <= 1 or not 0 <= preserve_highlights <= 1:
        raise ValueError("strength and preserve_highlights must be in [0, 1]")
    rgba = source.convert("RGBA")
    gray = rgba.convert("RGB").convert("L")
    target = Image.new("RGB", rgba.size, colour)
    lum = gray.point(lambda value: max(0, min(255, round(
        value * (1-preserve_highlights) + 255 * preserve_highlights))))
    shaded = ImageChops.multiply(target, Image.merge("RGB", (lum, lum, lum)))
    tinted = Image.blend(rgba.convert("RGB"), shaded, strength)
    tinted.putalpha(rgba.getchannel("A"))
    return tinted


def apply_mask(source: Image.Image, mask: Image.Image,
               colour: tuple[int, int, int], strength: float = 1.0) -> Image.Image:
    rgba = source.convert("RGBA")
    if mask.size != rgba.size:
        raise ValueError("material mask dimensions must match source image")
    recoloured = recolour_luminance(rgba, colour, strength)
    recoloured.putalpha(ImageChops.multiply(rgba.getchannel("A"), mask.convert("L")))
    result = rgba.copy()
    result.alpha_composite(recoloured)
    return result


def compose_layers(manifest: dict, root: Path, selections: dict[str, str],
                   output: Path, palette: dict[str, list[int]] | None = None) -> None:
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
    for part in sorted(selected, key=lambda item: (item.get("layer", 0), item["slot"], item["id"])):
        layer = Image.open(root / part["asset"]).convert("RGBA")
        if "canvas_size" in part and list(layer.size) != part["canvas_size"]:
            raise ValueError(f"{part['id']} has size {layer.size}; expected {part['canvas_size']}")
        if palette and part.get("material") in palette:
            layer = recolour_luminance(layer, tuple(palette[part["material"]]))
        result.alpha_composite(layer, tuple(part.get("anchor", [0, 0])))
    output.parent.mkdir(parents=True, exist_ok=True)
    result.save(output, optimize=True)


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
    extract.add_argument("source", type=Path); extract.add_argument("output", type=Path)
    extract.add_argument("--columns", type=int, required=True); extract.add_argument("--rows", type=int, required=True)
    extract.add_argument("--names", nargs="*"); extract.add_argument("--padding", type=int, default=2)
    tint = sub.add_parser("recolour")
    tint.add_argument("source", type=Path); tint.add_argument("output", type=Path)
    tint.add_argument("--colour", type=parse_colour, required=True)
    tint.add_argument("--strength", type=float, default=1.0)
    tint.add_argument("--preserve-highlights", type=float, default=0.35)
    compose = sub.add_parser("compose")
    compose.add_argument("manifest", type=Path); compose.add_argument("root", type=Path)
    compose.add_argument("output", type=Path); compose.add_argument("--select", action="append", default=[])
    compose.add_argument("--palette", type=Path)
    args = parser.parse_args()
    if args.command == "extract-grid":
        entries = extract_grid(args.source, args.output, args.columns, args.rows, args.names, args.padding)
        (args.output / "extraction.json").write_text(json.dumps(entries, indent=2), encoding="utf-8")
    elif args.command == "recolour":
        recolour_luminance(Image.open(args.source), args.colour, args.strength,
                           args.preserve_highlights).save(args.output, optimize=True)
    elif args.command == "compose":
        selections = dict(item.split("=", 1) for item in args.select)
        palette = json.loads(args.palette.read_text()) if args.palette else None
        if palette and "materials" in palette:
            palette = palette["materials"]
        compose_layers(load_manifest(args.manifest), args.root, selections, args.output, palette)


if __name__ == "__main__":
    main()
