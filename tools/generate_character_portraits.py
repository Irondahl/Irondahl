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
    elif name == "balanced":
        face = [(46, 40), (82, 40), (90, 46), (95, 58), (93, 84), (87, 101),
                (77, 112), (64, 118), (51, 112), (41, 101), (35, 84), (33, 58), (38, 46)]
        left_ear = [(35, 65), (29, 68), (27, 77), (31, 88), (40, 91), (44, 82)]
        right_ear = [(93, 65), (99, 68), (101, 77), (97, 88), (88, 91), (84, 82)]
    elif name == "broad":
        face = [(44, 40), (84, 40), (93, 47), (99, 59), (97, 85), (90, 103),
                (78, 115), (64, 120), (50, 115), (38, 103), (31, 85), (29, 59), (35, 47)]
        left_ear = [(31, 66), (25, 69), (23, 78), (28, 90), (39, 93), (43, 83)]
        right_ear = [(97, 66), (103, 69), (105, 78), (100, 90), (89, 93), (85, 83)]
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
    mask = Image.new("RGBA", CANVAS, (255, 255, 255, 0))
    mask.putalpha(image.getchannel("A"))
    return image, mask


def build() -> dict[str, Image.Image]:
    result: dict[str, Image.Image] = {}
    for name in ("narrow", "balanced", "broad"):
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
