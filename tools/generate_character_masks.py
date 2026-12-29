#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 right-ward
# SPDX-License-Identifier: BUSL-1.1
"""Generate exact-palette material masks for Irondahl's bundled 64x96 portraits."""
from __future__ import annotations

import argparse
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
SOURCE_ROOT = ROOT / "data/assets/characters/parts"
OUTPUT_ROOT = ROOT / "data/assets/characters/masks"
CANVAS = (64, 96)

# Selected source colours are recolourable; omitted colours retain outlines/details.
MASK_RULES: dict[str, dict[str, set[tuple[int, int, int]]]] = {
    "face/ashen": {"skin": {(182,143,131),(128,95,90),(209,170,160),(156,102,95)}},
    "face/olive": {"skin": {(167,125,97),(111,81,70),(194,147,112),(142,100,91)}},
    "face/pale": {"skin": {(197,169,154),(146,118,110),(222,194,176)}},
    "hair/charcoal_short": {"hair": {(85,80,92),(37,36,45)}},
    "hair/silver_long": {"hair": {(119,119,131),(176,169,176)}},
    "hair/russet_cropped": {"hair": {(165,109,82),(101,63,56)}},
    "body/warden": {
        "fabric": {(85,70,80),(41,40,51),(74,70,82),(121,99,106)},
        "accent": {(160,138,115)},
    },
    "body/traveler": {
        "fabric": {(53,47,53),(121,99,106)},
        "leather": {(102,80,71),(178,138,101)},
    },
    "body/shroud": {"fabric": {(52,53,65),(32,33,43),(85,70,80),(120,108,131),(121,99,106)}},
    "headgear/hood": {"fabric": {(48,45,59),(90,80,97),(37,35,45),(129,115,137)}},
    "headgear/circlet": {"metal": {(178,154,114),(74,62,63),(198,180,139),(109,116,130)}},
    "headgear/cap": {"leather": {(71,58,53),(128,98,78),(177,139,101)}},
    "accessory/scarf": {"fabric": {(113,63,70),(87,52,62),(180,122,112)}},
    "accessory/pendant": {"metal": {(52,44,50),(177,154,119),(158,121,97),(210,183,136)}},
    "accessory/fur_collar": {"fabric": {(99,84,90),(176,154,139)}},
}


MASK_FILE_STEMS = {
    "hair/charcoal_short": "hair_charcoal",
    "hair/silver_long": "hair_silver",
    "hair/russet_cropped": "hair_russet",
    "headgear/hood": "hood",
    "headgear/circlet": "circlet",
    "headgear/cap": "cap",
    "accessory/scarf": "scarf",
    "accessory/pendant": "pendant",
    "accessory/fur_collar": "fur_collar",
}


def generate(source_root: Path, output_root: Path, check: bool = False) -> int:
    count_written = 0
    for part, materials in MASK_RULES.items():
        source_path = source_root / f"{part}.png"
        if not source_path.is_file():
            raise FileNotFoundError(f"missing source portrait: {source_path}")
        with Image.open(source_path) as opened:
            source = opened.convert("RGBA")
        if source.size != CANVAS:
            raise ValueError(f"{source_path}: expected {CANVAS}, got {source.size}")

        pixels = source.load()
        source_colours = {p[:3] for p in source.getdata() if p[3] > 0}
        claimed: set[tuple[int, int, int]] = set()
        for material, colours in materials.items():
            if claimed & colours:
                raise ValueError(f"{part}: overlapping material palettes")
            claimed |= colours
            missing = colours - source_colours
            if missing:
                raise ValueError(f"{part}/{material}: source colours missing: {sorted(missing)}")

            mask = Image.new("RGBA", CANVAS, (0, 0, 0, 0))
            mask_pixels = mask.load()
            selected = 0
            for y in range(CANVAS[1]):
                for x in range(CANVAS[0]):
                    pixel = pixels[x, y]
                    if pixel[3] and pixel[:3] in colours:
                        mask_pixels[x, y] = (255, 255, 255, pixel[3])
                        selected += 1
            if selected == 0:
                raise ValueError(f"{part}/{material}: empty mask")

            destination = output_root / f"{MASK_FILE_STEMS.get(part, part.replace('/', '_'))}_{material}.png"
            if check:
                if not destination.is_file():
                    raise FileNotFoundError(f"missing generated mask: {destination}")
                with Image.open(destination) as existing:
                    if existing.convert("RGBA").tobytes() != mask.tobytes():
                        raise ValueError(f"stale generated mask: {destination}")
            else:
                destination.parent.mkdir(parents=True, exist_ok=True)
                mask.save(destination, format="PNG", optimize=True)
            count_written += 1
    return count_written


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source-root", type=Path, default=SOURCE_ROOT)
    parser.add_argument("--output-root", type=Path, default=OUTPUT_ROOT)
    parser.add_argument("--check", action="store_true",
                        help="verify committed masks match current source palettes")
    args = parser.parse_args()
    count = generate(args.source_root, args.output_root, args.check)
    print(f"{'Verified' if args.check else 'Generated'} {count} character material masks.")


if __name__ == "__main__":
    main()
