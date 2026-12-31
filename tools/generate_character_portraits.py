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
CANVAS = (128, 192)


def make_head_shape(name: str) -> tuple[Image.Image, Image.Image]:
    outline = (23, 23, 31, 255)
    shadow = (128, 95, 90, 255)
    base = (156, 102, 95, 255)
    middle = (182, 143, 131, 255)
    light = (209, 170, 160, 255)
    if name == "narrow":
        face = [(48, 40), (80, 40), (87, 46), (91, 58), (89, 82), (84, 98),
                (76, 108), (64, 115), (52, 108), (44, 98), (39, 82), (37, 58), (41, 46)]
        left_ear = [(37, 65), (31, 68), (29, 76), (32, 86), (39, 89), (43, 82)]
        right_ear = [(91, 65), (97, 68), (99, 76), (96, 86), (89, 89), (85, 82)]
    else:
        raise ValueError(f"unknown head shape: {name}")

    image = Image.new("RGBA", CANVAS, (0, 0, 0, 0))
    draw = ImageDraw.Draw(image)
    draw.polygon(left_ear, fill=outline)
    draw.polygon([(x + 2, y + 2) for x, y in left_ear], fill=base)
    draw.polygon([(x + 4, y + 7) for x, y in left_ear[:3]], fill=shadow)
    draw.polygon(right_ear, fill=outline)
    draw.polygon([(x - 2, y + 2) for x, y in right_ear], fill=base)
    draw.polygon([(x - 4, y + 7) for x, y in right_ear[:3]], fill=shadow)
    draw.polygon(face, fill=outline)
    inner = [(x + (1 if x < 64 else -1), y + 1) for x, y in face]
    draw.polygon(inner, fill=base)
    draw.polygon([(39, 52), (49, 43), (61, 43), (61, 103), (53, 109),
                  (45, 101), (38, 84)], fill=shadow)
    draw.polygon([(69, 44), (82, 44), (91, 54), (91, 82), (84, 99),
                  (76, 107), (69, 104)], fill=middle)
    draw.polygon([(73, 48), (82, 49), (87, 58), (85, 72), (78, 70)], fill=light)
    draw.polygon([(42, 84), (51, 88), (57, 98), (52, 104), (44, 98)], fill=base)
    draw.polygon([(76, 87), (86, 83), (84, 98), (76, 106), (70, 100)], fill=light)
    # The nose is fixed in the base structure; it is not a selectable layer.
    draw.line([(64, 68), (64, 83), (61, 89), (64, 91), (68, 90)], fill=shadow, width=2)
    draw.line([(66, 72), (66, 84)], fill=middle, width=1)
    draw.point((67, 88), fill=light)

    mask = Image.new("RGBA", CANVAS, (0, 0, 0, 0))
    mask_draw = ImageDraw.Draw(mask)
    mask_draw.polygon(inner, fill=(255, 255, 255, 255))
    mask_draw.polygon([(x + 2, y + 2) for x, y in left_ear], fill=(255, 255, 255, 255))
    mask_draw.polygon([(x - 2, y + 2) for x, y in right_ear], fill=(255, 255, 255, 255))
    return image, mask


def feature(draw_fn, material: str | None = None) -> tuple[Image.Image, Image.Image | None]:
    image = Image.new("RGBA", CANVAS, (0, 0, 0, 0))
    draw_fn(ImageDraw.Draw(image))
    if material is None:
        return image, None
    # The source layer's alpha bounds visible pixels; a full white mask recolours only that art.
    mask = Image.new("RGBA", CANVAS, (255, 255, 255, 255))
    return image, mask


def build() -> dict[str, Image.Image]:
    result: dict[str, Image.Image] = {}
    for name in ("narrow",):
        head, skin_mask = make_head_shape(name)
        result[f"parts/face/head_shape_{name}.png"] = head
        result[f"masks/head_shape_{name}_skin.png"] = skin_mask

    deep = (23, 23, 31, 255)
    dark = (35, 34, 40, 255)
    hair = (41, 38, 39, 255)

    def eyes_almond(draw):
        for x in (49, 73):
            draw.line([(x, 74), (x + 3, 72), (x + 7, 73), (x + 9, 75)], fill=deep, width=2)
            draw.line([(x + 1, 75), (x + 4, 77), (x + 7, 77), (x + 9, 75)], fill=dark, width=1)
            draw.rectangle((x + 4, 73, x + 6, 76), fill=(116, 132, 145, 255))
            draw.line([(x + 5, 74), (x + 5, 75)], fill=deep, width=1)
            draw.point((x + 4, 73), fill=(220, 225, 226, 255))

    def eyes_deep_set(draw):
        for x in (49, 73):
            draw.line([(x, 73), (x + 3, 72), (x + 7, 72), (x + 9, 74)], fill=deep, width=3)
            draw.line([(x + 1, 76), (x + 4, 77), (x + 7, 77), (x + 9, 75)], fill=dark, width=1)
            draw.rectangle((x + 4, 74, x + 6, 76), fill=(116, 132, 145, 255))
            draw.point((x + 5, 75), fill=deep)
            draw.point((x + 4, 74), fill=(220, 225, 226, 255))

    def eyes_narrow(draw):
        for x in (49, 73):
            draw.line([(x, 74), (x + 3, 73), (x + 7, 73), (x + 9, 74)], fill=deep, width=2)
            draw.line([(x + 2, 75), (x + 5, 76), (x + 8, 75)], fill=dark, width=1)
            draw.rectangle((x + 4, 73, x + 6, 75), fill=(116, 132, 145, 255))
            draw.point((x + 5, 74), fill=deep)
            draw.point((x + 4, 73), fill=(220, 225, 226, 255))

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
        # A broad upper-lip centre with two clearly descending tapered handles.
        draw.polygon([(56, 91), (60, 91), (63, 93), (64, 95), (61, 96), (59, 99),
                      (56, 101), (54, 99), (53, 96), (54, 93)], fill=hair)
        draw.polygon([(72, 91), (68, 91), (65, 93), (64, 95), (67, 96), (69, 99),
                      (72, 101), (74, 99), (75, 96), (74, 93)], fill=hair)
        draw.polygon([(59, 92), (69, 92), (68, 96), (64, 97), (60, 96)], fill=hair)
        draw.line([(55, 95), (58, 96), (60, 95)], fill=(64, 58, 58, 255), width=1)
        draw.line([(68, 95), (70, 96), (73, 95)], fill=(64, 58, 58, 255), width=1)
        draw.point((54, 99), fill=deep)
        draw.point((73, 99), fill=deep)

    def stubble(draw):
        rows = {
            87: [43, 48, 53, 76, 81, 86],
            90: [44, 49, 54, 75, 80, 85],
            93: [45, 50, 55, 74, 79, 84],
            96: [47, 52, 56, 73, 77, 82],
            99: [49, 54, 57, 72, 75, 80],
            102: [52, 56, 59, 70, 73, 77],
            105: [55, 59, 63, 68, 72],
            108: [58, 62, 66, 70],
            111: [61, 65, 68],
            113: [63, 66],
        }
        for y, xs in rows.items():
            for x in xs:
                if 58 <= x <= 71 and y <= 102:
                    continue
                draw.point((x, y), fill=hair)
                if (x + y) % 3 == 0:
                    draw.point((x + 1, y), fill=(64, 58, 58, 255))

    def short_beard(draw):
        # Full cheek-to-cheek coverage follows the narrow jaw and joins beneath the chin.
        draw.polygon([(41, 84), (46, 88), (49, 95), (53, 101), (58, 106), (64, 109),
                      (70, 106), (75, 101), (79, 95), (82, 88), (87, 84), (87, 95),
                      (83, 103), (78, 110), (72, 115), (64, 118), (56, 115),
                      (50, 110), (45, 103), (41, 95)], fill=hair)
        draw.polygon([(46, 94), (51, 100), (56, 106), (64, 111), (72, 106),
                      (77, 100), (82, 94), (79, 104), (72, 112), (64, 115),
                      (56, 112), (49, 104)], fill=(64, 58, 58, 255))
        draw.line([(49, 96), (53, 103), (58, 108)], fill=(83, 72, 70, 255), width=1)
        draw.line([(79, 96), (75, 103), (70, 108)], fill=(83, 72, 70, 255), width=1)
        draw.line([(60, 112), (64, 114), (68, 112)], fill=(83, 72, 70, 255), width=1)
        moustache(draw)

    def full_beard(draw):
        # Denser cheek coverage and a longer silhouette extending below the chin.
        draw.polygon([(40, 82), (46, 86), (49, 94), (53, 101), (57, 108), (64, 112),
                      (71, 108), (75, 101), (79, 94), (82, 86), (88, 82), (89, 97),
                      (86, 108), (81, 117), (74, 124), (64, 129), (54, 124),
                      (47, 117), (42, 108), (39, 97)], fill=hair)
        draw.polygon([(44, 95), (50, 101), (55, 109), (64, 115), (73, 109),
                      (78, 101), (84, 95), (82, 108), (74, 119), (64, 124),
                      (54, 119), (46, 108)], fill=(64, 58, 58, 255))
        draw.line([(48, 94), (53, 104), (59, 113)], fill=(83, 72, 70, 255), width=1)
        draw.line([(80, 94), (75, 104), (69, 113)], fill=(83, 72, 70, 255), width=1)
        draw.line([(59, 120), (64, 123), (69, 120)], fill=(83, 72, 70, 255), width=1)
        moustache(draw)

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
    # Iris masks cover only coloured pixels, preserving the pupil and catchlight.
    for name, top, bottom in (("almond", 73, 76), ("deep_set", 74, 76), ("narrow", 73, 75)):
        mask = Image.new("RGBA", CANVAS, (0, 0, 0, 0))
        mask_draw = ImageDraw.Draw(mask)
        for x in (49, 73):
            mask_draw.rectangle((x + 4, top, x + 6, bottom), fill=(255, 255, 255, 255))
            mask_draw.point((x + 5, 74 if name != "deep_set" else 75), fill=(0, 0, 0, 0))
            if name == "almond":
                mask_draw.point((x + 5, 75), fill=(0, 0, 0, 0))
            mask_draw.point((x + 4, top), fill=(0, 0, 0, 0))
        result[f"masks/eyes_{name}_iris.png"] = mask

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
