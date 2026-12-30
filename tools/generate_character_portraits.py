#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 right-ward
# SPDX-License-Identifier: BUSL-1.1
"""Generate Irondahl's layered 128x192 portrait head and facial-feature assets."""
from __future__ import annotations

import argparse
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
CHARACTER_ROOT = ROOT / "data/assets/characters"
SOURCE_FACE = CHARACTER_ROOT / "parts/face/ashen.png"
SOURCE_SKIN_MASK = CHARACTER_ROOT / "masks/face_ashen_skin.png"
CANVAS = (128, 192)
EYES = ((26, 36), (38, 36), (26, 37), (38, 37))


def transform(image: Image.Image, horizontal_scale: float) -> Image.Image:
    width, height = image.size
    scaled_width = round(width * horizontal_scale)
    scaled = image.resize((scaled_width, height), Image.Resampling.NEAREST)
    result = Image.new("RGBA", image.size, (0, 0, 0, 0))
    result.alpha_composite(scaled, ((width - scaled_width) // 2, 0))
    return result


def feature(draw_fn, material: str | None = None) -> tuple[Image.Image, Image.Image | None]:
    image = Image.new("RGBA", CANVAS, (0, 0, 0, 0))
    draw_fn(ImageDraw.Draw(image))
    if material is None:
        return image, None
    mask = Image.new("RGBA", CANVAS, (255, 255, 255, 0))
    mask.putalpha(image.getchannel("A"))
    return image, mask


def build() -> dict[str, Image.Image]:
    if not SOURCE_FACE.is_file() or not SOURCE_SKIN_MASK.is_file():
        raise FileNotFoundError("the source ashen face and its skin mask are required")
    with Image.open(SOURCE_FACE) as source:
        head = source.convert("RGBA").resize(CANVAS, Image.Resampling.NEAREST)
    with Image.open(SOURCE_SKIN_MASK) as source:
        skin = source.convert("RGBA").resize(CANVAS, Image.Resampling.NEAREST)

    # The old face illustration's eye pixels are removed from the shared head
    # base and explicitly returned to the skin mask. Eyes are authored separately.
    for x, y in EYES:
        for dx in range(2):
            for dy in range(2):
                px, py = x * 2 + dx, y * 2 + dy
                head.putpixel((px, py), (182, 143, 131, 255))
                skin.putpixel((px, py), (255, 255, 255, 255))

    result: dict[str, Image.Image] = {}
    for name, scale in (("narrow", 0.88), ("balanced", 1.0), ("broad", 1.12)):
        result[f"parts/face/head_shape_{name}.png"] = transform(head, scale)
        result[f"masks/head_shape_{name}_skin.png"] = transform(skin, scale)

    deep = (23, 23, 31, 255)
    dark = (35, 34, 40, 255)
    hair = (41, 38, 39, 255)

    def eyes_almond(draw):
        for x in (49, 73):
            draw.line([(x, 74), (x + 3, 72), (x + 7, 73), (x + 9, 75)], fill=deep, width=2)
            draw.line([(x + 1, 75), (x + 4, 77), (x + 7, 77), (x + 9, 75)], fill=dark, width=1)
            draw.rectangle((x + 4, 73, x + 6, 76), fill=deep)
            draw.point((x + 5, 74), fill=(150, 135, 120, 255))

    def eyes_deep_set(draw):
        for x in (49, 73):
            draw.line([(x, 73), (x + 3, 72), (x + 7, 72), (x + 9, 74)], fill=deep, width=3)
            draw.line([(x + 1, 76), (x + 4, 77), (x + 7, 77), (x + 9, 75)], fill=dark, width=1)
            draw.rectangle((x + 4, 74, x + 6, 76), fill=deep)
            draw.point((x + 5, 75), fill=(150, 135, 120, 255))

    def eyes_narrow(draw):
        for x in (49, 73):
            draw.line([(x, 74), (x + 3, 73), (x + 7, 73), (x + 9, 74)], fill=deep, width=2)
            draw.line([(x + 2, 75), (x + 5, 76), (x + 8, 75)], fill=dark, width=1)
            draw.point((x + 5, 74), fill=(150, 135, 120, 255))

    def brow_natural(draw):
        for x in (48, 73):
            draw.line([(x, 68), (x + 3, 66), (x + 7, 67), (x + 9, 68)], fill=hair, width=2)

    def brow_straight(draw):
        for x in (48, 73):
            draw.line([(x, 67), (x + 4, 66), (x + 8, 67), (x + 9, 67)], fill=hair, width=2)

    def brow_heavy(draw):
        for x in (48, 73):
            draw.line([(x, 68), (x + 2, 65), (x + 7, 65), (x + 10, 68)], fill=hair, width=3)

    def mouth_neutral(draw):
        draw.line([(59, 99), (63, 98), (67, 98), (71, 99)], fill=deep, width=2)
        draw.point((65, 100), fill=(128, 95, 90, 255))

    def mouth_firm(draw):
        draw.line([(58, 99), (62, 98), (67, 98), (72, 99)], fill=deep, width=2)
        draw.line([(61, 101), (68, 101)], fill=(128, 95, 90, 255), width=1)

    def mouth_smile(draw):
        draw.line([(58, 98), (62, 99), (66, 99), (71, 97)], fill=deep, width=2)
        draw.point((65, 101), fill=(128, 95, 90, 255))

    def moustache(draw):
        draw.line([(56, 92), (60, 94), (64, 93), (68, 94), (72, 92)], fill=hair, width=3)
        draw.line([(62, 95), (66, 95)], fill=deep, width=1)

    def stubble(draw):
        for y in range(96, 108, 3):
            for x in range(51 + (y % 2), 78, 4):
                draw.point((x, y), fill=hair)

    def short_beard(draw):
        draw.polygon([(50, 94), (56, 96), (61, 97), (66, 97), (72, 96), (78, 94),
                      (76, 105), (70, 110), (60, 110), (53, 106)], fill=hair)
        draw.polygon([(54, 97), (61, 99), (67, 99), (74, 97), (72, 104), (66, 107), (59, 106)],
                    fill=(64, 58, 58, 255))

    def full_beard(draw):
        draw.polygon([(48, 94), (55, 96), (61, 97), (67, 97), (74, 96), (80, 94),
                      (79, 108), (73, 116), (63, 120), (54, 116), (49, 108)], fill=hair)
        draw.polygon([(53, 99), (61, 101), (68, 101), (75, 99), (73, 109), (64, 114), (56, 109)],
                    fill=(64, 58, 58, 255))

    def goatee(draw):
        draw.line([(56, 94), (61, 96), (66, 96), (72, 94)], fill=hair, width=2)
        draw.polygon([(59, 100), (64, 102), (69, 100), (68, 110), (64, 113), (60, 110)], fill=hair)

    def scar_cheek(draw):
        draw.line([(78, 84), (75, 87), (77, 89), (73, 92)], fill=(205, 154, 145, 255), width=2)

    def scar_brow(draw):
        draw.line([(79, 66), (83, 63), (86, 65), (90, 62)], fill=(205, 154, 145, 255), width=2)

    def scar_lip(draw):
        draw.line([(75, 98), (79, 100), (82, 98)], fill=(205, 154, 145, 255), width=2)

    def age_mature(draw):
        for x in (47, 73):
            draw.line([(x, 80), (x + 3, 81), (x + 6, 80)], fill=(104, 77, 75, 255), width=1)
            draw.line([(x + 1, 84), (x + 4, 85)], fill=(156, 102, 95, 255), width=1)

    def age_weathered(draw):
        age_mature(draw)
        draw.line([(54, 59), (59, 58), (64, 59)], fill=(128, 95, 90, 255), width=1)
        draw.line([(73, 59), (78, 58), (82, 59)], fill=(128, 95, 90, 255), width=1)
        draw.line([(51, 90), (54, 93), (55, 96)], fill=(128, 95, 90, 255), width=1)
        draw.line([(77, 90), (74, 93), (73, 96)], fill=(128, 95, 90, 255), width=1)

    features = {
        "eyes_almond": (eyes_almond, None),
        "eyes_deep_set": (eyes_deep_set, None),
        "eyes_narrow": (eyes_narrow, None),
        "eyebrows_natural": (brow_natural, "hair"),
        "eyebrows_straight": (brow_straight, "hair"),
        "eyebrows_heavy": (brow_heavy, "hair"),
        "mouth_neutral": (mouth_neutral, None),
        "mouth_firm": (mouth_firm, None),
        "mouth_slight_smile": (mouth_smile, None),
        "facial_hair_moustache": (moustache, "hair"),
        "facial_hair_stubble": (stubble, "hair"),
        "facial_hair_short_beard": (short_beard, "hair"),
        "facial_hair_full_beard": (full_beard, "hair"),
        "facial_hair_goatee": (goatee, "hair"),
        "scars_cheek": (scar_cheek, None),
        "scars_brow": (scar_brow, None),
        "scars_lip": (scar_lip, None),
        "age_mature": (age_mature, None),
        "age_weathered": (age_weathered, None),
    }
    for name, (draw_fn, material) in features.items():
        image, mask = feature(draw_fn, material)
        result[f"parts/face/{name}.png"] = image
        if mask is not None:
            result[f"masks/{name}_{material}.png"] = mask
    return result


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true",
                        help="verify committed portrait layers match generated output")
    args = parser.parse_args()
    generated = build()
    failures = []
    for relative, image in generated.items():
        destination = CHARACTER_ROOT / relative
        if args.check:
            if not destination.is_file():
                failures.append(f"missing: {relative}")
                continue
            with Image.open(destination) as existing:
                if existing.size != image.size or existing.convert("RGBA").tobytes() != image.tobytes():
                    failures.append(f"stale: {relative}")
        else:
            destination.parent.mkdir(parents=True, exist_ok=True)
            image.save(destination, format="PNG", optimize=True)
    if failures:
        raise SystemExit("\n".join(failures))
    print(f"{'Verified' if args.check else 'Generated'} {len(generated)} portrait layers and masks.")


if __name__ == "__main__":
    main()
