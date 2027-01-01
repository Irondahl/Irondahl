#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2027 right-ward
# SPDX-License-Identifier: BUSL-1.1
"""Generate modular, four-direction spatial character part atlases.

Each part is an independent transparent 192x384 RGBA atlas: six 32x48
columns by eight rows (north/east/south/west, idle then walk). The atlas is
composed at runtime; no complete-character sheet is produced or consumed.
Requires Pillow: python -m pip install Pillow
"""
from __future__ import annotations

import argparse
import json
from pathlib import Path
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "data/assets/spatial/characters"
FRAME = (32, 48)
COLUMNS, ROWS = 6, 8
SIZE = (FRAME[0] * COLUMNS, FRAME[1] * ROWS)
DIRECTIONS = ("north", "east", "south", "west")
PALETTE = {
    "outline": (18, 18, 22, 255), "shadow": (31, 31, 36, 255),
    "dark": (49, 46, 45, 255), "leather": (76, 64, 58, 255),
    "brown": (104, 78, 66, 255), "skin_shadow": (133, 94, 77, 255),
    "skin": (164, 119, 96, 255), "skin_light": (190, 148, 119, 255),
    "pale": (207, 171, 142, 255), "steel": (63, 70, 76, 255),
    "steel_mid": (83, 92, 96, 255), "steel_light": (112, 119, 116, 255),
    "steel_high": (145, 145, 132, 255), "coat": (35, 43, 48, 255),
    "coat_light": (51, 61, 66, 255), "coat_trim": (76, 83, 83, 255),
    "gold": (116, 94, 62, 255), "gold_mid": (150, 123, 76, 255),
    "gold_light": (183, 155, 102, 255), "hair_dark": (94, 58, 48, 255),
    "hair_brown": (125, 75, 56, 255), "hair_russet": (155, 91, 62, 255),
    "fur": (202, 184, 151, 255),
}
PARTS = {
    "head_narrow": ("head_shape", 20, ["portrait.head_shape.narrow"]),
    "body_warden": ("body", 10, ["portrait.body.warden"]),
    "body_traveler": ("body", 10, ["portrait.body.traveler"]),
    "body_shroud": ("body", 10, ["portrait.body.shroud"]),
    "anatomy_legs": ("legs", 5, ["spatial.anatomy.legs"]),
    "anatomy_arms": ("arms", 15, ["spatial.anatomy.arms"]),
    "hair_charcoal": ("hair", 30, ["portrait.hair.charcoal_short"]),
    "hair_silver": ("hair", 30, ["portrait.hair.silver_long"]),
    "hair_russet": ("hair", 30, ["portrait.hair.russet_cropped"]),
    "hood": ("headgear", 40, ["portrait.headgear.hood"]),
    "circlet": ("headgear", 40, ["portrait.headgear.circlet"]),
    "cap": ("headgear", 40, ["portrait.headgear.cap"]),
    "scarf": ("accessory", 16, ["portrait.accessory.scarf"]),
    "pendant": ("accessory", 17, ["portrait.accessory.pendant"]),
    "fur_collar": ("accessory", 18, ["portrait.accessory.fur_collar"]),
}

PART_MATERIALS = {
    "head_narrow": {
        "skin": [
            "brown",
            "skin_shadow",
            "skin",
            "skin_light",
            "pale"
        ]
    },
    "body_warden": {
        "fabric": [
            "coat",
            "coat_light"
        ],
        "accent": [
            "gold_mid",
            "gold_light"
        ],
        "leather": [
            "leather"
        ]
    },
    "body_traveler": {
        "fabric": [
            "brown"
        ],
        "leather": [
            "leather"
        ],
        "accent": [
            "gold_mid"
        ]
    },
    "body_shroud": {
        "fabric": [
            "shadow",
            "dark"
        ]
    },
    "anatomy_arms": {
        "fabric": [
            "steel",
            "steel_mid"
        ],
        "skin": [
            "skin"
        ]
    },
    "anatomy_legs": {
        "fabric": [
            "coat"
        ],
        "leather": [
            "leather"
        ]
    },
    "hair_charcoal": {
        "hair": [
            "hair_dark",
            "hair_brown"
        ]
    },
    "hair_silver": {
        "hair": [
            "steel_mid",
            "steel_light",
            "steel_high"
        ]
    },
    "hair_russet": {
        "hair": [
            "hair_russet",
            "hair_brown"
        ]
    },
    "hood": {
        "fabric": [
            "coat"
        ],
        "hair": [
            "hair_dark"
        ]
    },
    "circlet": {
        "metal": [
            "gold_mid"
        ],
        "accent": [
            "gold_light"
        ]
    },
    "cap": {
        "leather": [
            "leather"
        ]
    },
    "scarf": {
        "fabric": [
            "steel_mid",
            "steel_light"
        ]
    },
    "pendant": {
        "metal": [
            "gold_mid",
            "gold_light"
        ]
    },
    "fur_collar": {
        "fabric": [
            "steel_light",
            "fur"
        ]
    }
}


def draw_part(name: str, image: Image.Image, direction: str, walking: bool, frame: int) -> None:
    d = ImageDraw.Draw(image)
    mirror = direction == "west"
    side = direction in ("east", "west")
    back = direction == "north"
    step = (1 if frame % 3 == 0 else -1 if frame % 3 == 1 else 0) if walking else 0
    flip = lambda points: [(31 - x, y) for x, y in points] if mirror else points
    def poly(points, color):
        d.polygon(flip(points), fill=PALETTE[color])
    def rect(x, y, w, h, color):
        if mirror:
            x = 32 - x - w
        d.rectangle((x, y, x + w - 1, y + h - 1), fill=PALETTE[color])

    if name.startswith("head_"):
        if back:
            poly([(8,10),(11,6),(21,6),(24,10),(23,17),(20,20),(11,20),(8,17)], "outline")
            poly([(10,10),(12,7),(20,7),(22,10),(22,17),(19,19),(12,19),(10,17)], "brown")
        elif side:
            poly([(9,8),(12,5),(21,6),(24,10),(22,15),(18,18),(12,17),(9,13)], "outline")
            poly([(11,8),(13,6),(20,7),(22,10),(20,14),(17,17),(13,16),(11,13)], "skin")
            rect(13,9,2,5,"skin_shadow"); rect(19,9,2,3,"skin_light")
            rect(21,12,2,2,"skin_shadow"); rect(18,15,3,1,"outline")
        else:
            poly([(8,8),(11,5),(21,5),(24,8),(24,15),(20,19),(12,19),(8,15)], "outline")
            poly([(10,8),(12,6),(20,6),(22,8),(22,15),(19,18),(13,18),(10,15)], "skin")
            rect(11,10,3,5,"skin_shadow"); rect(19,9,3,3,"skin_light")
            rect(14,15,4,1,"skin_shadow"); rect(12,11,2,1,"outline")
            rect(19,11,2,1,"outline"); rect(13,12,1,1,"outline"); rect(20,12,1,1,"outline")

    elif name.startswith("body_"):
        tone = "coat" if name == "body_warden" else "brown" if name == "body_traveler" else "shadow"
        poly([(11,17),(14,16),(18,16),(21,17),(24,20),(23,33),(9,33),(8,20)], "outline")
        poly([(12,18),(15,17),(18,17),(21,18),(23,21),(22,32),(10,32),(9,21)], tone)
        rect(14,19,2,10,"leather" if name == "body_traveler" else "coat_light")
        rect(19,19,2,10,"coat_light" if name == "body_warden" else "dark")
        if name == "body_warden":
            rect(15,19,3,12,"coat_light"); rect(15,22,1,7,"gold_mid"); rect(19,22,1,7,"gold_mid")
        elif name == "body_traveler":
            rect(12,21,2,7,"leather"); rect(20,21,2,7,"leather"); rect(15,29,2,2,"gold_mid")
        else:
            poly([(12,22),(20,22),(22,33),(10,33)], "shadow"); rect(15,22,2,9,"dark")

    elif name == "anatomy_arms":
        poly([(9,18),(12,18),(13,22),(11+step,28),(10+step,32),(7+step,31),(8,26)], "outline")
        poly([(10,19),(12,19),(12,22),(10+step,28),(9+step,31),(8+step,30),(9,25)], "steel")
        poly([(20,18),(23,19),(24,25),(25-step,30),(23-step,32),(21-step,30),(21,25)], "outline")
        poly([(21,19),(22,20),(23,25),(24-step,30),(22-step,31),(22,25)], "steel")
        rect(8+step,29,2,3,"skin"); rect(22-step,29,2,3,"skin")

    elif name == "anatomy_legs":
        poly([(11,31),(16,31),(16+step,41),(15+step,45),(10+step,45),(9+step,42)], "outline")
        poly([(12,32),(15,32),(15+step,41),(14+step,43),(11+step,43),(10+step,41)], "coat")
        poly([(17,31),(21,31),(22-step,41),(24-step,44),(18-step,45),(17-step,42)], "outline")
        poly([(18,32),(20,32),(21-step,41),(22-step,43),(19-step,43),(18-step,41)], "coat")
        rect(10+step,43,5,2,"leather"); rect(18-step,43,6,2,"leather")

    elif name.startswith("hair_"):
        tone = "steel_mid" if name == "hair_silver" else "hair_russet" if name == "hair_russet" else "hair_dark"
        highlight = "steel_light" if name == "hair_silver" else "hair_brown"
        if back or side:
            poly([(8,8),(11,5),(21,5),(24,8),(25,17),(22,20),(10,20),(7,17)], "outline")
            poly([(10,8),(12,6),(20,6),(22,8),(23,17),(20,18),(11,18),(9,16)], tone)
        else:
            poly([(8,9),(10,5),(14,4),(18,4),(22,6),(24,10),(23,13),(20,11),(18,8),(13,8),(11,12),(8,13)], "outline")
            poly([(9,9),(11,6),(14,5),(18,5),(21,7),(23,10),(21,10),(18,7),(13,7),(10,11)], tone)
        rect(12,6,3,2,highlight)

    elif name == "hood":
        poly([(7,17),(8,8),(12,4),(20,4),(24,8),(25,18),(22,22),(10,22)], "outline")
        poly([(9,17),(10,9),(13,6),(19,6),(22,9),(23,17),(21,20),(11,20)], "coat")
        poly([(12,9),(16,7),(20,10),(21,17),(18,19),(12,18)], "hair_dark")
    elif name == "circlet":
        poly([(9,10),(10,7),(12,8),(14,9),(18,9),(20,8),(22,7),(23,11),(21,12),(11,12)], "outline")
        poly([(10,9),(12,8),(14,10),(18,10),(20,8),(22,9),(22,10),(11,11)], "gold_mid")
        rect(15,8,2,2,"gold_light")
    elif name == "cap":
        poly([(8,10),(10,6),(14,4),(20,5),(23,9),(23,12),(11,13)], "outline")
        poly([(10,9),(13,6),(19,6),(22,9),(21,11),(11,11)], "leather")
        poly([(17,11),(27,12),(24,14),(18,13)], "outline")
    elif name == "scarf":
        poly([(10,17),(13,16),(19,16),(22,18),(21,23),(18,25),(13,23),(10,21)], "outline")
        poly([(11,18),(13,17),(19,17),(21,19),(20,22),(17,23),(13,22),(11,20)], "steel_mid")
        poly([(17,22),(20,22),(21,33),(18,35),(16,32)], "outline")
        rect(18,24,2,8,"steel_light")
    elif name == "pendant":
        rect(15,20,2,7,"outline"); rect(15,21,1,5,"gold_mid")
        poly([(14,26),(16,25),(18,27),(17,30),(15,30)], "outline")
        poly([(15,27),(16,26),(17,27),(16,29)], "gold_light")
    elif name == "fur_collar":
        poly([(9,17),(12,15),(15,17),(18,16),(22,18),(24,22),(21,25),(18,22),(14,24),(10,22),(8,20)], "outline")
        poly([(10,18),(12,17),(15,19),(18,18),(21,19),(22,22),(20,23),(17,21),(14,22),(11,21)], "steel_light")
        rect(11,18,2,2,"fur"); rect(19,19,2,2,"fur")


def generate_part(name: str) -> Image.Image:
    atlas = Image.new("RGBA", SIZE, (0, 0, 0, 0))
    for direction_index, direction in enumerate(DIRECTIONS):
        for mode in range(2):
            for frame in range(COLUMNS):
                frame_image = Image.new("RGBA", FRAME, (0, 0, 0, 0))
                draw_part(name, frame_image, direction, mode == 1, frame)
                atlas.alpha_composite(frame_image, (frame * FRAME[0], (direction_index * 2 + mode) * FRAME[1]))
    return atlas


def build() -> dict:
    OUT.mkdir(parents=True, exist_ok=True)
    manifest_parts = []
    for name, (slot, layer, portrait_ids) in PARTS.items():
        filename = f"{name}.png"
        generate_part(name).save(OUT / filename, optimize=True)
        manifest_parts.append({
            "id": name, "slot": slot, "layer": layer,
            "asset": f"spatial/characters/{filename}",
            "portrait_ids": portrait_ids,
            "spatial_material_colors": {
                material: [list(PALETTE[colour][:3]) for colour in colours]
                for material, colours in PART_MATERIALS.get(name, {}).items()
            },
            "canvas_size": list(SIZE),
            "frame_size": list(FRAME),
            "columns": COLUMNS, "rows": ROWS,
            "directions": list(DIRECTIONS),
            "idle_rows": [0, 2, 4, 6], "walk_rows": [1, 3, 5, 7],
        })
    manifest = {
        "schema_version": 1, "frame_width": FRAME[0], "frame_height": FRAME[1],
        "columns": COLUMNS, "rows": ROWS, "direction_order": list(DIRECTIONS),
        "row_order": ["north_idle", "north_walk", "east_idle", "east_walk",
                      "south_idle", "south_walk", "west_idle", "west_walk"],
        "parts": manifest_parts,
    }
    (OUT / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    return manifest


def validate() -> list[str]:
    manifest_path = OUT / "manifest.json"
    if not manifest_path.is_file():
        return ["missing manifest.json; run the generator first"]
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    errors = []
    if manifest.get("frame_width") != 32 or manifest.get("frame_height") != 48:
        errors.append("frame dimensions must remain 32x48")
    if manifest.get("columns") != 6 or manifest.get("rows") != 8:
        errors.append("atlas dimensions must remain 6x8")
    seen = set()
    for part in manifest.get("parts", []):
        if part.get("id") in seen:
            errors.append(f"duplicate part id: {part.get('id')}")
        seen.add(part.get("id"))
        path = ROOT / "data/assets" / part["asset"]
        try:
            with Image.open(path) as image:
                rgba = image.convert("RGBA")
                if rgba.size != SIZE:
                    errors.append(f"{part['id']}: expected RGBA {SIZE}, got {image.size}")
                alpha = rgba.getchannel("A")
                if alpha.getbbox() is None:
                    errors.append(f"{part['id']}: atlas is fully transparent")
        except (OSError, KeyError) as exc:
            errors.append(f"{part.get('id', '<unknown>')}: {exc}")
    return errors


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="validate generated atlases without changing them")
    args = parser.parse_args()
    if args.check:
        errors = validate()
        if errors:
            raise SystemExit("\n".join(errors))
        print(f"Validated {len(PARTS)} modular spatial character atlases.")
    else:
        manifest = build()
        errors = validate()
        if errors:
            raise SystemExit("\n".join(errors))
        print(f"Generated and validated {len(manifest['parts'])} modular spatial character atlases.")


if __name__ == "__main__":
    main()
