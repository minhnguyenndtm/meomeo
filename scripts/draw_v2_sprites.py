#!/usr/bin/env python3
"""
Clean v2 sprite atlas generator for MeoMeo (Option A: Desk 5x5 @ 150x120, Roam 6x4 @ 84x96).

- Desk (assets/sprites/desk.png, 750x600):
  100% hand-crafted procedural pixel art modeled on ref/raw_desk.png with smooth shading,
  zero speckles, compact chubby paws (mirrored cleanly around cx=75), and crisp 180-deg keycaps.
- Roam (assets/sprites/roam.png, 504x384):
  Native pixel-grid recovery from ref/raw_roam.png with hue-strict quantization,
  interior fur majority-despeckle, and clean 1px outlines.

Also generates 4 labeled review sheets in out/ (and optional --review-dir) for visual QA.
"""

from __future__ import annotations

import argparse
import colorsys
from collections import Counter, deque
from pathlib import Path
from statistics import median
from PIL import Image, ImageDraw

DESK_CELL_W, DESK_CELL_H = 150, 120
ROAM_CELL_W, ROAM_CELL_H = 84, 96

# --- Master Cat Palette (exact RGBs matched by meomeo-render::swap_cat_pixel) ---
CAT_OUTLINE = (14, 15, 20)
CAT_FUR_DARK = (30, 32, 42)
CAT_FUR_MID = (46, 50, 62)
CAT_FUR_LIGHT = (66, 71, 86)
CAT_PINK_DARK = (176, 98, 114)
CAT_PINK_LIGHT = (228, 140, 154)
CAT_EYE_DARK = (112, 58, 16)
CAT_EYE_MID = (188, 108, 28)
CAT_EYE_BRIGHT = (244, 188, 68)
CAT_EYE_WHITE = (252, 252, 255)
CAT_EYE_BLUE = (156, 174, 232)

# --- Master Keyboard / Desk Palette (exact RGBs matched by swap_keyboard_desk_pixel) ---
DESK_OUTLINE = (18, 20, 26)
PAD_DARK = (52, 56, 70)
KB_SHADOW = (112, 120, 138)
KB_MID = (174, 182, 198)
KB_LIGHT = (222, 228, 238)
KB_WHITE = (248, 250, 255)

# Non-cat accessory / LED colors
HP_CYAN = (72, 212, 248)
HP_MAGENTA = (232, 92, 208)
HP_FRAME_DARK = (26, 28, 36)
HP_FRAME_MID = (58, 62, 78)
HP_FRAME_LIGHT = (96, 102, 122)

# Skin swap tables for preview review sheets (mirrors sprites.rs)
SKIN_SWAPS: dict[str, dict[tuple[int, int, int], tuple[int, int, int]]] = {
    "Black": {},
    "Orange": {
        CAT_OUTLINE: (72, 34, 16),
        CAT_FUR_DARK: (194, 96, 36),
        CAT_FUR_MID: (238, 142, 62),
        CAT_FUR_LIGHT: (252, 194, 122),
        CAT_EYE_DARK: (28, 48, 28),
        CAT_EYE_MID: (74, 178, 86),
        CAT_EYE_BRIGHT: (142, 232, 128),
    },
    "White": {
        CAT_OUTLINE: (76, 74, 92),
        CAT_FUR_DARK: (190, 192, 208),
        CAT_FUR_MID: (234, 235, 244),
        CAT_FUR_LIGHT: (254, 252, 255),
        CAT_EYE_DARK: (26, 44, 72),
        CAT_EYE_MID: (78, 162, 240),
        CAT_EYE_BRIGHT: (146, 218, 255),
    },
    "Siamese": {
        CAT_OUTLINE: (58, 38, 30),
        CAT_FUR_DARK: (98, 68, 52),
        CAT_FUR_MID: (228, 210, 184),
        CAT_FUR_LIGHT: (248, 238, 220),
        CAT_EYE_DARK: (28, 58, 112),
        CAT_EYE_MID: (72, 148, 236),
        CAT_EYE_BRIGHT: (156, 216, 255),
    },
    "Calico": {
        CAT_OUTLINE: (52, 32, 24),
        CAT_FUR_DARK: (118, 72, 44),
        CAT_FUR_MID: (232, 148, 74),
        CAT_FUR_LIGHT: (250, 242, 226),
        CAT_EYE_DARK: (68, 44, 18),
        CAT_EYE_MID: (156, 112, 42),
        CAT_EYE_BRIGHT: (226, 188, 88),
    },
}

KB_SWAPS: dict[str, dict[tuple[bool, tuple[int, int, int]], tuple[int, int, int]]] = {
    "Dark": {},
    "RetroBeige": {
        (True, DESK_OUTLINE): (62, 54, 44),
        (True, PAD_DARK): (154, 144, 124),
        (True, KB_SHADOW): (182, 172, 152),
        (True, KB_MID): (222, 214, 192),
        (True, KB_LIGHT): (242, 236, 218),
        (True, KB_WHITE): (204, 194, 174),
        (False, DESK_OUTLINE): (78, 56, 40),
        (False, KB_SHADOW): (168, 128, 92),
        (False, KB_LIGHT): (206, 168, 126),
        (False, KB_WHITE): (236, 210, 176),
    },
    "Pastel": {
        (True, DESK_OUTLINE): (82, 64, 92),
        (True, PAD_DARK): (196, 176, 198),
        (True, KB_SHADOW): (162, 212, 198),
        (True, KB_MID): (204, 240, 228),
        (True, KB_LIGHT): (246, 252, 250),
        (True, KB_WHITE): (252, 198, 218),
        (False, DESK_OUTLINE): (92, 68, 102),
        (False, KB_SHADOW): (208, 172, 204),
        (False, KB_LIGHT): (232, 204, 228),
        (False, KB_WHITE): (248, 228, 244),
    },
}


# =============================================================================
# Helpers
# =============================================================================


def add_outline(img: Image.Image, outline_rgb: tuple[int, int, int], thickness: int = 1) -> Image.Image:
    w, h = img.size
    src = img.load()
    out = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    dst = out.load()
    r2 = thickness * thickness + (1 if thickness > 1 else 0)
    offsets = [
        (dx, dy)
        for dy in range(-thickness, thickness + 1)
        for dx in range(-thickness, thickness + 1)
        if not (dx == 0 and dy == 0) and (dx * dx + dy * dy <= r2)
    ]
    for y in range(h):
        for x in range(w):
            if src[x, y][3] > 0:
                dst[x, y] = src[x, y]
                continue
            for dx, dy in offsets:
                nx, ny = x + dx, y + dy
                if 0 <= nx < w and 0 <= ny < h and src[nx, ny][3] > 0:
                    dst[x, y] = (*outline_rgb, 255)
                    break
    return out


def strip_top_seam_outline(img: Image.Image, seam_y: int) -> None:
    px = img.load()
    w, h = img.size
    for y in range(max(0, seam_y - 2), min(h, seam_y + 2)):
        for x in range(w):
            if px[x, y][:3] == CAT_OUTLINE and y + 2 < h and px[x, y + 2][3] > 0 and px[x, y + 2][:3] != CAT_OUTLINE:
                px[x, y] = (0, 0, 0, 0)


def mirror_cell_about_cx(cell: Image.Image, cx: int = 75) -> Image.Image:
    w, h = cell.size
    src = cell.load()
    dst_img = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    dst = dst_img.load()
    for y in range(h):
        for xl in range(1, w):
            xr = 2 * cx - xl
            if 1 <= xr < w:
                dst[xr, y] = src[xl, y]
    return dst_img


def verify_paw_mirror(left_img: Image.Image, right_img: Image.Image, cx: int = 75) -> None:
    w, h = left_img.size
    lpx = left_img.load()
    rpx = right_img.load()
    for y in range(h):
        assert lpx[0, y][3] == 0 and rpx[0, y][3] == 0, f"x=0 must be empty at y={y}"
        for x in range(1, w):
            mx = 2 * cx - x
            assert lpx[x, y] == rpx[mx, y], f"mirror mismatch ({x},{y}) vs ({mx},{y})"


# =============================================================================
# DESK ATLAS (5x5 @ 150x120) — Hand-crafted Procedural Pixel Art
# =============================================================================


def make_desk_bg_cell() -> Image.Image:
    img = Image.new("RGBA", (DESK_CELL_W, DESK_CELL_H), (0, 0, 0, 0))
    px = img.load()

    # 1. Clean horizontal desk slab (x = 6..143, y = 68..116)
    x0, x1, y0, y1 = 6, 143, 68, 116
    for x in range(x0, x1 + 1):
        for y in range(y0, y1 + 1):
            if (x in (x0, x1)) and (y in (y0, y1)):
                continue
            if y <= y0 + 1 or x <= x0 + 1 or x >= x1 - 1 or y >= y1 - 1:
                px[x, y] = (*DESK_OUTLINE, 255)
            elif y >= y1 - 3:
                px[x, y] = (*KB_SHADOW, 255)
            elif y >= y1 - 6:
                px[x, y] = (*KB_LIGHT, 255)
            else:
                px[x, y] = (*KB_WHITE, 255)

    # 2. Centered mechanical keyboard housing (x = 18..131, y = 72..109)
    kx0, ky0, kx1, ky1 = 18, 72, 131, 109
    for y in range(ky0, ky1 + 1):
        for x in range(kx0, kx1 + 1):
            if (x in (kx0, kx1)) and (y in (ky0, ky1)):
                continue
            is_border = (
                x <= kx0 + 1
                or x >= kx1 - 1
                or y <= ky0 + 1
                or y >= ky1 - 1
            )
            px[x, y] = (*DESK_OUTLINE, 255) if is_border else (*PAD_DARK, 255)

    # 3. Crisp HSV RGB strip at y = 107, x = 21..=128
    span = 128 - 21
    for x in range(21, 129):
        hue = (x - 21) / span
        r, g, b = colorsys.hsv_to_rgb(hue, 0.85, 1.0)
        px[x, 107] = (int(r * 255), int(g * 255), int(b * 255), 255)

    # 4. 5 integer-aligned 180-deg rotated keycap rows (x = 22..127, width = 106 px)
    # Each row: 4px tall keycap (1px KB_LIGHT top, 2px KB_MID body, 1px KB_SHADOW bevel) + 2px gap
    rows_spec = [
        # Row 1 (y=74..77, closest to cat): Spacebar row -> sum(widths)+gaps = 106
        (74, [7, 7, 8, 8, 42, 8, 8, 11], -1),
        # Row 2 (y=80..83): Shift row
        (80, [17] + [6] * 10 + [18], -1),
        # Row 3 (y=86..89): Enter left (accent white) / Caps right
        (86, [15] + [6] * 11 + [12], 0),
        # Row 4 (y=92..95): Backslash left / Tab right
        (92, [10] + [6] * 12 + [11], -1),
        # Row 5 (y=98..101): Backspace left / Esc right (accent white)
        (98, [13] + [6] * 12 + [7], 13),
    ]
    for ry, widths, accent_idx in rows_spec:
        cx = 22
        for idx, kw in enumerate(widths):
            is_acc = idx == accent_idx
            for kx in range(cx, cx + kw):
                px[kx, ry] = (*KB_WHITE, 255) if is_acc else (*KB_LIGHT, 255)
                px[kx, ry + 1] = (*KB_WHITE, 255) if is_acc else (*KB_MID, 255)
                px[kx, ry + 2] = (*KB_LIGHT, 255) if is_acc else (*KB_MID, 255)
                px[kx, ry + 3] = (*KB_MID, 255) if is_acc else (*KB_SHADOW, 255)
            cx += kw + 1

    return img


def make_cat_body_cell(mode: str) -> Image.Image:
    """
    Draws plump symmetric v2 Desk cat body in 150x120 cell, strictly clipped y < 68.
    mode in {"idle", "half_blink", "doze", "hunt"}.
    """
    fill = Image.new("RGBA", (DESK_CELL_W, DESK_CELL_H), (0, 0, 0, 0))
    draw = ImageDraw.Draw(fill)

    cx = 75
    dy = 12 if mode == "doze" else 0
    perk = 2 if mode == "hunt" else 0
    top_y = 14 + dy

    # 1. Symmetric pointed ears
    draw.polygon([(cx - 32, top_y + 14), (cx - 24, top_y - 9 - perk), (cx - 8, top_y + 3)], fill=(*CAT_FUR_MID, 255))
    draw.polygon([(cx + 32, top_y + 14), (cx + 24, top_y - 9 - perk), (cx + 8, top_y + 3)], fill=(*CAT_FUR_MID, 255))

    # 2. Plump chubby rounded cheeks/head + shoulders to y=68
    draw.ellipse([cx - 35, top_y, cx + 35, top_y + 46], fill=(*CAT_FUR_MID, 255))
    draw.ellipse([cx - 37, top_y + 16, cx + 37, top_y + 48], fill=(*CAT_FUR_MID, 255))
    draw.polygon(
        [(cx - 34, top_y + 34), (cx - 38, 70), (cx + 38, 70), (cx + 34, top_y + 34)],
        fill=(*CAT_FUR_MID, 255),
    )

    fpx = fill.load()
    for y in range(68, DESK_CELL_H):
        for x in range(DESK_CELL_W):
            fpx[x, y] = (0, 0, 0, 0)

    # 3. Smooth deliberate fur shading (top forehead highlight + subtle lower-body shadow)
    for y in range(68):
        for x in range(DESK_CELL_W):
            if fpx[x, y][3] == 0:
                continue
            dist_top = y - top_y
            if 2 <= dist_top <= 11 and abs(x - cx) <= 22:
                fpx[x, y] = (*CAT_FUR_LIGHT, 255)
            elif dist_top < 2 and 14 <= abs(x - cx) <= 25:
                fpx[x, y] = (*CAT_FUR_LIGHT, 255)
            elif y >= 62:
                fpx[x, y] = (*CAT_FUR_DARK, 255)

    # 4. Smooth 2-tone pink inner ears
    draw.polygon([(cx - 26, top_y + 11), (cx - 22, top_y - 3 - perk), (cx - 12, top_y + 5)], fill=(*CAT_PINK_DARK, 255))
    draw.polygon([(cx - 24, top_y + 10), (cx - 21, top_y), (cx - 14, top_y + 6)], fill=(*CAT_PINK_LIGHT, 255))
    draw.polygon([(cx + 26, top_y + 11), (cx + 22, top_y - 3 - perk), (cx + 12, top_y + 5)], fill=(*CAT_PINK_DARK, 255))
    draw.polygon([(cx + 24, top_y + 10), (cx + 21, top_y), (cx + 14, top_y + 6)], fill=(*CAT_PINK_LIGHT, 255))

    for y in range(68, DESK_CELL_H):
        for x in range(DESK_CELL_W):
            fpx[x, y] = (0, 0, 0, 0)

    # 5. Crisp 2px dark outline + clean clip at y < 68
    out = add_outline(fill, CAT_OUTLINE, 2)
    opx = out.load()
    for y in range(68, DESK_CELL_H):
        for x in range(DESK_CELL_W):
            opx[x, y] = (0, 0, 0, 0)

    # 6. Nose & mouth centered at x=75
    ny = 39 + dy
    for dx in (-1, 0, 1):
        opx[cx + dx, ny] = (*CAT_PINK_LIGHT, 255)
    opx[cx, ny + 1] = (*CAT_PINK_DARK, 255)

    if mode == "hunt":
        for my in range(ny + 3, ny + 8):
            for mx in range(cx - 2, cx + 3):
                is_rim = my in (ny + 3, ny + 7) or mx in (cx - 2, cx + 2)
                opx[mx, my] = (*CAT_OUTLINE, 255) if is_rim else (*CAT_PINK_DARK, 255)
        opx[cx, ny + 5] = (*CAT_PINK_LIGHT, 255)
        opx[cx - 1, ny + 5] = (*CAT_PINK_LIGHT, 255)
    else:
        opx[cx, ny + 2] = (*CAT_OUTLINE, 255)
        for mx, my in [
            (cx - 5, ny + 3), (cx - 4, ny + 4), (cx - 3, ny + 4), (cx - 2, ny + 4), (cx - 1, ny + 3),
            (cx + 1, ny + 3), (cx + 2, ny + 4), (cx + 3, ny + 4), (cx + 4, ny + 4), (cx + 5, ny + 3),
        ]:
            if my < 68:
                opx[mx, my] = (*CAT_OUTLINE, 255)

    # 7. Baked sleepy/dozing eyes for half_blink and doze
    if mode == "half_blink":
        for ex in (cx - 14, cx + 14):
            ey = 35
            for dx in range(-4, 5):
                opx[ex + dx, ey - 1] = (*CAT_OUTLINE, 255)
                opx[ex + dx, ey] = (*CAT_OUTLINE, 255)
            for dx in range(-3, 4):
                opx[ex + dx, ey + 1] = (*CAT_PINK_DARK, 255)
        for bx in (cx - 23, cx + 20):
            for dx in range(4):
                opx[bx + dx, 39] = (*CAT_PINK_LIGHT, 255)
    elif mode == "doze":
        for ex in (cx - 14, cx + 14):
            ey = 47
            for ox_e, oy_e in [(-4, 0), (-3, 1), (-2, 1), (-1, 1), (0, 1), (1, 1), (2, 1), (3, 1), (4, 0)]:
                opx[ex + ox_e, ey + oy_e] = (*CAT_OUTLINE, 255)

    return out


def make_paw_cell(kind: str) -> Image.Image:
    """
    Compact, chubby Bongo-cat paws proportioned cleanly to the 74px-wide head.
    Only left paws are drawn here; right paws are mirrored around cx=75.
    """
    fill = Image.new("RGBA", (DESK_CELL_W, DESK_CELL_H), (0, 0, 0, 0))
    draw = ImageDraw.Draw(fill)

    if kind == "left_raised":
        draw.ellipse([35, 45, 51, 61], fill=(*CAT_FUR_LIGHT, 255))
        draw.rectangle([35, 53, 51, 67], fill=(*CAT_FUR_MID, 255))
        out = add_outline(fill, CAT_OUTLINE, 2)
        opx = out.load()
        for y in range(68, DESK_CELL_H):
            for x in range(DESK_CELL_W):
                opx[x, y] = (0, 0, 0, 0)
        for py in range(56, 61):
            for px_c in range(40, 47):
                if py == 56 and px_c in (40, 46):
                    continue
                opx[px_c, py] = (*CAT_PINK_DARK, 255) if py == 56 else (*CAT_PINK_LIGHT, 255)
        for bx, by in [(38, 52), (43, 50), (48, 52)]:
            opx[bx, by] = (*CAT_PINK_DARK, 255)
            opx[bx, by + 1] = (*CAT_PINK_LIGHT, 255)
            opx[bx - 1, by + 1] = (*CAT_PINK_DARK, 255)
            opx[bx + 1, by + 1] = (*CAT_PINK_LIGHT, 255)
        return out

    if kind == "left_mid":
        # Open top seam at y=58 so hovering paw merges seamlessly from the body
        draw.rectangle([38, 55, 50, 68], fill=(*CAT_FUR_MID, 255))
        draw.ellipse([36, 62, 52, 75], fill=(*CAT_FUR_LIGHT, 255))
        out = add_outline(fill, CAT_OUTLINE, 2)
        opx = out.load()
        for y in range(58):
            for x in range(DESK_CELL_W):
                opx[x, y] = (0, 0, 0, 0)
        return out

    # left_slap_outer (cx=45) or left_slap_inner (cx=59): open top seam at y=63
    cx = 45 if kind == "left_slap_outer" else 59
    draw.rectangle([cx - 6, 60, cx + 6, 77], fill=(*CAT_FUR_MID, 255))
    draw.ellipse([cx - 8, 70, cx + 8, 84], fill=(*CAT_FUR_LIGHT, 255))
    out = add_outline(fill, CAT_OUTLINE, 2)
    opx = out.load()
    for y in range(63):
        for x in range(DESK_CELL_W):
            opx[x, y] = (0, 0, 0, 0)
    opx[cx - 3, 85] = (*CAT_FUR_DARK, 255)
    opx[cx + 3, 85] = (*CAT_FUR_DARK, 255)
    return out


def make_headphones_cell() -> Image.Image:
    """Over-ear gaming headphones hugging the 74px head (cx=75, y=3..46)."""
    fill = Image.new("RGBA", (DESK_CELL_W, DESK_CELL_H), (0, 0, 0, 0))
    fpx = fill.load()
    cx, cy = 75.0, 31.0

    for y in range(4, 34):
        for x in range(32, 119):
            dx = x - cx
            dy = y - cy
            outer = (dx / 41.0) ** 2 + (dy / 26.5) ** 2
            inner = (dx / 35.5) ** 2 + (dy / 21.0) ** 2
            if outer <= 1.0 and inner >= 1.0:
                if outer > 0.85:
                    fpx[x, y] = (*HP_FRAME_LIGHT, 255)
                elif outer > 0.68:
                    fpx[x, y] = (*HP_FRAME_MID, 255)
                else:
                    fpx[x, y] = (*HP_FRAME_DARK, 255)

    draw = ImageDraw.Draw(fill)
    draw.rounded_rectangle([32, 28, 41, 45], radius=3, fill=(*HP_FRAME_MID, 255))
    draw.rounded_rectangle([35, 29, 41, 44], radius=2, fill=(*HP_FRAME_DARK, 255))
    draw.rounded_rectangle([109, 28, 118, 45], radius=3, fill=(*HP_FRAME_MID, 255))
    draw.rounded_rectangle([109, 29, 115, 44], radius=2, fill=(*HP_FRAME_DARK, 255))

    out = add_outline(fill, DESK_OUTLINE, 1)
    opx = out.load()

    for x in range(38, 113):
        dx = x - cx
        y_mid = round(cy - 23.8 * max(0.0, 1.0 - (dx / 38.2) ** 2) ** 0.5)
        if 5 <= y_mid <= 30:
            col = HP_CYAN if abs(dx) < 28 else HP_MAGENTA
            opx[x, y_mid] = (*col, 255)
            opx[x, y_mid + 1] = (*col, 255)

    for y in range(31, 43):
        opx[34, y] = (*HP_CYAN, 255)
        opx[115, y] = (*HP_CYAN, 255)
    for y in range(34, 40):
        opx[36, y] = (*HP_MAGENTA, 255)
        opx[113, y] = (*HP_MAGENTA, 255)

    return out


def make_glasses_cell() -> Image.Image:
    """Sleek pixel sunglasses centered over Desk eyes (61, 35) and (89, 35)."""
    img = Image.new("RGBA", (DESK_CELL_W, DESK_CELL_H), (0, 0, 0, 0))
    px = img.load()

    for lx0, lx1 in [(52, 68), (82, 98)]:
        for y in range(30, 40):
            for x in range(lx0, lx1 + 1):
                if (x in (lx0, lx1)) and (y in (30, 39)):
                    continue
                is_rim = x == lx0 or x == lx1 or y == 30 or y == 39
                if is_rim:
                    px[x, y] = (*DESK_OUTLINE, 255)
                elif y <= 32:
                    px[x, y] = (*HP_FRAME_MID, 255)
                else:
                    px[x, y] = (*HP_FRAME_DARK, 255)
        px[lx0 + 3, 32] = (*HP_CYAN, 255)
        px[lx0 + 4, 32] = (*KB_WHITE, 255)
        px[lx0 + 3, 33] = (*HP_CYAN, 255)
        px[lx0 + 2, 33] = (*HP_FRAME_LIGHT, 255)

    for x in range(69, 82):
        px[x, 32] = (*DESK_OUTLINE, 255)
        px[x, 33] = (*HP_FRAME_MID, 255)
    for x in range(42, 52):
        px[x, 33] = (*DESK_OUTLINE, 255)
    for x in range(99, 109):
        px[x, 33] = (*DESK_OUTLINE, 255)
    return img


def make_bow_cell() -> Image.Image:
    """Cute multi-tone rose ribbon bow beside viewer-right ear (cx=96, cy=14)."""
    fill = Image.new("RGBA", (DESK_CELL_W, DESK_CELL_H), (0, 0, 0, 0))
    draw = ImageDraw.Draw(fill)
    bow_shadow = (164, 42, 76)
    bow_mid = (224, 78, 118)
    bow_light = (248, 134, 164)
    draw.polygon([(87, 9), (95, 14), (87, 19)], fill=(*bow_mid, 255))
    draw.polygon([(105, 9), (97, 14), (105, 19)], fill=(*bow_mid, 255))
    draw.polygon([(88, 10), (93, 13), (88, 15)], fill=(*bow_light, 255))
    draw.polygon([(104, 10), (99, 13), (104, 15)], fill=(*bow_light, 255))
    draw.polygon([(93, 16), (89, 22), (92, 22), (95, 17)], fill=(*bow_shadow, 255))
    draw.polygon([(99, 16), (103, 22), (100, 22), (97, 17)], fill=(*bow_shadow, 255))
    draw.rectangle([94, 12, 98, 16], fill=(*bow_shadow, 255))
    draw.rectangle([95, 13, 97, 15], fill=(*bow_light, 255))
    return add_outline(fill, DESK_OUTLINE, 1)


def make_beanie_cell() -> Image.Image:
    """Cozy ribbed knit beanie sitting snug between ears (cx=75, y=4..22)."""
    fill = Image.new("RGBA", (DESK_CELL_W, DESK_CELL_H), (0, 0, 0, 0))
    draw = ImageDraw.Draw(fill)
    knit_shadow = (146, 44, 56)
    knit_mid = (204, 74, 88)
    knit_light = (232, 112, 124)
    cuff_light = (242, 142, 152)

    draw.ellipse([70, 3, 80, 10], fill=(*KB_WHITE, 255))
    draw.chord([54, 7, 96, 30], start=180, end=360, fill=(*knit_mid, 255))
    px = fill.load()
    for x in range(56, 95):
        for y in range(8, 18):
            if px[x, y][3] > 0 and px[x, y][:3] == knit_mid:
                if (x - 56) % 4 == 0:
                    px[x, y] = (*knit_shadow, 255)
                elif (x - 56) % 4 == 2:
                    px[x, y] = (*knit_light, 255)
    draw.rectangle([52, 17, 98, 22], fill=(*cuff_light, 255))
    for x in range(54, 97, 3):
        px[x, 18] = (*knit_shadow, 255)
        px[x, 19] = (*knit_shadow, 255)
        px[x, 20] = (*knit_shadow, 255)
    return add_outline(fill, DESK_OUTLINE, 1)


def make_crown_cell() -> Image.Image:
    """Crisp 3-peak golden pixel crown with smooth shading & ruby gem (cx=75, y=4..16)."""
    fill = Image.new("RGBA", (DESK_CELL_W, DESK_CELL_H), (0, 0, 0, 0))
    px = fill.load()
    gold_hi = (255, 228, 118)
    gold_mid = (242, 186, 52)
    gold_dark = (192, 126, 22)
    ruby = (228, 62, 86)
    ruby_hi = (252, 142, 162)

    # Base band (x=64..86, y=12..15)
    for y in range(12, 16):
        for x in range(64, 87):
            if y == 15 or x >= 84:
                px[x, y] = (*gold_dark, 255)
            elif y == 12:
                px[x, y] = (*gold_hi, 255)
            else:
                px[x, y] = (*gold_mid, 255)

    # Left & right peaks
    for x0 in (64, 83):
        for y in range(8, 12):
            for x in range(x0, x0 + 4):
                if y == 8 and x in (x0, x0 + 3):
                    continue
                px[x, y] = (*gold_hi, 255) if x == x0 + 1 else (*gold_mid, 255)
    # Center tall peak
    for y in range(5, 12):
        half = 1 if y <= 7 else (2 if y <= 9 else 3)
        for dx in range(-half, half + 1):
            px[75 + dx, y] = (*gold_hi, 255) if dx < 0 else ((*gold_dark, 255) if dx == half else (*gold_mid, 255))

    # Ruby center gem
    for y in (12, 13, 14):
        for x in (74, 75, 76):
            px[x, y] = (*ruby_hi, 255) if (x == 74 and y == 12) else (*ruby, 255)

    return add_outline(fill, DESK_OUTLINE, 1)


def make_coffee_mug_cell() -> Image.Image:
    fill = Image.new("RGBA", (DESK_CELL_W, DESK_CELL_H), (0, 0, 0, 0))
    draw = ImageDraw.Draw(fill)
    body = (244, 236, 224)
    shade = (198, 186, 170)
    coffee = (114, 68, 40)
    draw.rectangle([127, 55, 137, 68], fill=(*body, 255))
    draw.rectangle([134, 55, 137, 68], fill=(*shade, 255))
    draw.rectangle([128, 56, 136, 58], fill=(*coffee, 255))
    draw.rectangle([138, 58, 141, 65], fill=(*shade, 255))
    draw.rectangle([138, 60, 139, 63], fill=(0, 0, 0, 0))
    out = add_outline(fill, DESK_OUTLINE, 1)
    opx = out.load()
    for sx, sy in [(130, 51), (131, 49), (134, 52), (134, 48)]:
        opx[sx, sy] = (*KB_WHITE, 200)
    return out


def make_mini_plant_cell() -> Image.Image:
    fill = Image.new("RGBA", (DESK_CELL_W, DESK_CELL_H), (0, 0, 0, 0))
    draw = ImageDraw.Draw(fill)
    pot = (194, 98, 58)
    pot_rim = (226, 134, 88)
    leaf_dark = (52, 142, 82)
    leaf_mid = (84, 198, 122)
    leaf_light = (132, 234, 158)
    draw.polygon([(129, 62), (139, 62), (137, 68), (131, 68)], fill=(*pot, 255))
    draw.rectangle([128, 59, 140, 62], fill=(*pot_rim, 255))
    draw.ellipse([127, 52, 134, 59], fill=(*leaf_dark, 255))
    draw.ellipse([134, 52, 141, 59], fill=(*leaf_dark, 255))
    draw.ellipse([130, 49, 138, 57], fill=(*leaf_mid, 255))
    draw.ellipse([132, 48, 136, 53], fill=(*leaf_light, 255))
    return add_outline(fill, DESK_OUTLINE, 1)


def make_desk_lamp_cell() -> Image.Image:
    fill = Image.new("RGBA", (DESK_CELL_W, DESK_CELL_H), (0, 0, 0, 0))
    px = fill.load()
    metal_dark = (58, 64, 78)
    metal_mid = (106, 114, 134)
    shade_warm = (218, 168, 72)
    shade_light = (248, 210, 116)
    bulb = (255, 246, 194)

    for x in range(131, 142):
        px[x, 67] = (*metal_mid, 255)
        px[x, 68] = (*metal_dark, 255)
    for y in range(50, 67):
        px[137, y] = (*metal_mid, 255)
        px[138, y] = (*metal_dark, 255)
    for i in range(6):
        px[136 - i, 50 - i // 2] = (*metal_mid, 255)
        px[136 - i, 51 - i // 2] = (*metal_dark, 255)
    for y in range(44, 51):
        w_half = (y - 43) // 2 + 2
        for x in range(131 - w_half, 132 + w_half):
            px[x, y] = (*shade_light, 255) if x <= 131 else (*shade_warm, 255)
    for x in range(128, 134):
        px[x, 51] = (*bulb, 255)

    out = add_outline(fill, DESK_OUTLINE, 1)
    opx = out.load()
    for gx, gy in [(129, 53), (130, 53), (131, 53), (129, 54), (130, 54)]:
        if opx[gx, gy][3] == 0:
            opx[gx, gy] = (255, 238, 156, 175)
    return out


def make_cactus_cell() -> Image.Image:
    fill = Image.new("RGBA", (DESK_CELL_W, DESK_CELL_H), (0, 0, 0, 0))
    draw = ImageDraw.Draw(fill)
    pot = (194, 98, 58)
    pot_rim = (226, 134, 88)
    c_dark = (52, 142, 82)
    c_light = (92, 220, 134)
    flower = (242, 98, 138)
    draw.polygon([(129, 62), (139, 62), (137, 68), (131, 68)], fill=(*pot, 255))
    draw.rectangle([128, 59, 140, 62], fill=(*pot_rim, 255))
    draw.rounded_rectangle([132, 46, 136, 59], radius=2, fill=(*c_light, 255))
    px = fill.load()
    for y in range(48, 59):
        px[136, y] = (*c_dark, 255)
    # Left & right arms
    draw.rectangle([128, 50, 131, 54], fill=(*c_light, 255))
    draw.rectangle([130, 53, 132, 55], fill=(*c_dark, 255))
    draw.rectangle([137, 49, 140, 53], fill=(*c_light, 255))
    draw.rectangle([136, 52, 138, 54], fill=(*c_dark, 255))
    # Pink blossom
    px[134, 44] = (*flower, 255)
    px[135, 44] = (*flower, 255)
    px[134, 45] = (*flower, 255)
    return add_outline(fill, DESK_OUTLINE, 1)


def build_desk_atlas(out_path: Path) -> Image.Image:
    atlas = Image.new("RGBA", (DESK_CELL_W * 5, DESK_CELL_H * 5), (0, 0, 0, 0))
    cells: dict[tuple[int, int], Image.Image] = {
        (0, 0): make_desk_bg_cell(),
        (1, 0): make_cat_body_cell("idle"),
        (2, 0): make_cat_body_cell("half_blink"),
        (3, 0): make_cat_body_cell("doze"),
        (4, 0): make_cat_body_cell("hunt"),
        (0, 1): make_paw_cell("left_raised"),
        (1, 1): make_paw_cell("left_mid"),
        (2, 1): make_paw_cell("left_slap_outer"),
        (3, 1): make_paw_cell("left_slap_inner"),
        (0, 3): make_headphones_cell(),
        (1, 3): make_glasses_cell(),
        (2, 3): make_bow_cell(),
        (3, 3): make_beanie_cell(),
        (4, 3): make_crown_cell(),
        (0, 4): make_coffee_mug_cell(),
        (1, 4): make_mini_plant_cell(),
        (2, 4): make_desk_lamp_cell(),
        (3, 4): make_cactus_cell(),
    }
    for col in range(4):
        mirrored = mirror_cell_about_cx(cells[(col, 1)], cx=75)
        verify_paw_mirror(cells[(col, 1)], mirrored, cx=75)
        cells[(col, 2)] = mirrored

    for (c, r), cell in cells.items():
        atlas.paste(cell, (c * DESK_CELL_W, r * DESK_CELL_H))

    out_path.parent.mkdir(parents=True, exist_ok=True)
    atlas.save(out_path, optimize=True)
    print(f"[OK] Saved {out_path} ({atlas.size}, {out_path.stat().st_size:,} bytes)")
    return atlas


# =============================================================================
# ROAM ATLAS (6x4 @ 84x96) — Native Grid Recovery + Hue-Strict + Smooth Fur
# =============================================================================


def remove_bg_and_shadow(img: Image.Image, tol: int = 46) -> Image.Image:
    rgba = img.convert("RGBA")
    w, h = rgba.size
    px = rgba.load()
    bg = px[2, 2][:3]
    tol_sq = tol * tol
    visited = bytearray(w * h)
    q: deque[tuple[int, int]] = deque()

    def push(x: int, y: int) -> None:
        idx = y * w + x
        if visited[idx]:
            return
        r, g, b, a = px[x, y]
        if a < 128 or ((r - bg[0]) ** 2 + (g - bg[1]) ** 2 + (b - bg[2]) ** 2) <= tol_sq:
            visited[idx] = 1
            q.append((x, y))

    for x in range(w):
        push(x, 0)
        push(x, h - 1)
    for y in range(h):
        push(0, y)
        push(w - 1, y)

    while q:
        x, y = q.popleft()
        px[x, y] = (0, 0, 0, 0)
        for nx, ny in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)):
            if 0 <= nx < w and 0 <= ny < h:
                push(nx, ny)

    # Pass 2: flood-fill cool/neutral light-grey floor shadow touching transparent borders
    visited2 = bytearray(w * h)
    q2: deque[tuple[int, int]] = deque()
    for y in range(h):
        for x in range(w):
            if px[x, y][3] == 0:
                visited2[y * w + x] = 1
                q2.append((x, y))
    while q2:
        x, y = q2.popleft()
        for nx, ny in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)):
            if 0 <= nx < w and 0 <= ny < h:
                idx = ny * w + nx
                if not visited2[idx]:
                    r, g, b, a = px[nx, ny]
                    if a < 128:
                        visited2[idx] = 1
                        q2.append((nx, ny))
                        continue
                    mn, mx = min(r, g, b), max(r, g, b)
                    if mn >= 95 and mx <= 215 and (mx - mn) <= 30 and r <= b + 5:
                        visited2[idx] = 1
                        px[nx, ny] = (0, 0, 0, 0)
                        q2.append((nx, ny))
    return rgba


def find_spans(flags: list[bool], min_size: int, merge_gap: int) -> list[tuple[int, int]]:
    raw: list[tuple[int, int]] = []
    start = None
    for i, f in enumerate(flags):
        if f and start is None:
            start = i
        elif not f and start is not None:
            raw.append((start, i))
            start = None
    if start is not None:
        raw.append((start, len(flags)))
    merged: list[tuple[int, int]] = []
    for s, e in raw:
        if merged and s - merged[-1][1] <= merge_gap:
            merged[-1] = (merged[-1][0], e)
        else:
            merged.append((s, e))
    return [(s, e) for s, e in merged if e - s >= min_size]


def extract_roam_grid(rgba: Image.Image) -> list[list[Image.Image]]:
    w, h = rgba.size
    px = rgba.load()
    col_has_ink = [any(px[x, y][3] > 0 for y in range(h)) for x in range(w)]
    col_spans = find_spans(col_has_ink, min_size=max(30, w // 30), merge_gap=10)
    assert len(col_spans) == 6, f"Expected 6 roam cols, got {len(col_spans)}"

    grid: list[list[Image.Image]] = [[] for _ in range(4)]
    for x0, x1 in col_spans:
        row_has_ink = [any(px[x, y][3] > 0 for x in range(x0, x1)) for y in range(h)]
        row_spans = find_spans(row_has_ink, min_size=max(24, h // 25), merge_gap=12)
        items: list[Image.Image] = []
        for y0, y1 in row_spans:
            crop = rgba.crop((x0, y0, x1, y1))
            bbox = crop.getbbox()
            if bbox:
                crop = crop.crop(bbox)
                if crop.width >= 20 and crop.height >= 20:
                    items.append(crop)
        assert len(items) == 4, f"Expected 4 rows in col {x0}..{x1}, got {len(items)}"
        for r_idx, item in enumerate(items):
            grid[r_idx].append(item)
    return grid


def sample_native_grid(spr: Image.Image, pitch: float) -> Image.Image:
    """Core-median sample each art pixel on a uniform pitch, eliminating resize blur."""
    w, h = spr.size
    gw = max(1, round(w / pitch))
    gh = max(1, round(h / pitch))
    spx = spr.load()
    out = Image.new("RGBA", (gw, gh), (0, 0, 0, 0))
    opx = out.load()

    for gy in range(gh):
        fy0 = gy * pitch
        fy1 = (gy + 1) * pitch
        sy0 = max(0, int(round(fy0 + pitch * 0.18)))
        sy1 = min(h, max(sy0 + 1, int(round(fy1 - pitch * 0.18))))
        for gx in range(gw):
            fx0 = gx * pitch
            fx1 = (gx + 1) * pitch
            sx0 = max(0, int(round(fx0 + pitch * 0.18)))
            sx1 = min(w, max(sx0 + 1, int(round(fx1 - pitch * 0.18))))

            rs, gs, bs = [], [], []
            total = 0
            for y in range(sy0, sy1):
                for x in range(sx0, sx1):
                    r, g, b, a = spx[x, y]
                    total += 1
                    if a >= 128:
                        rs.append(r)
                        gs.append(g)
                        bs.append(b)
            if total > 0 and len(rs) * 2 >= total:
                opx[gx, gy] = (int(median(rs)), int(median(gs)), int(median(bs)), 255)
    return out


def quantize_roam_hue_strict(spr: Image.Image, allow_low_pink: bool) -> Image.Image:
    """Hue-strict quantization + interior fur smoothing + clean outline."""
    w, h = spr.size
    spx = spr.load()
    out = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    opx = out.load()

    for y in range(h):
        for x in range(w):
            r, g, b, a = spx[x, y]
            if a < 128:
                continue
            luma = 0.299 * r + 0.587 * g + 0.114 * b

            # Neutral bright white catchlight
            if r > 195 and g > 195 and b > 195 and (max(r, g, b) - min(r, g, b)) < 28:
                opx[x, y] = (*CAT_EYE_WHITE, 255)
            # Warm golden-amber eyes
            elif r >= b + 16 and g >= b + 6 and luma > 38:
                if luma > 155:
                    opx[x, y] = (*CAT_EYE_BRIGHT, 255)
                elif luma > 95:
                    opx[x, y] = (*CAT_EYE_MID, 255)
                else:
                    opx[x, y] = (*CAT_EYE_DARK, 255)
            # Hue-strict pink (ears/nose/tongue/paw pads only)
            elif r > g + 22 and b >= g - 8 and r > 125:
                if not allow_low_pink and y > h * 0.70:
                    opx[x, y] = (*CAT_OUTLINE, 255)
                else:
                    opx[x, y] = (*(CAT_PINK_LIGHT if luma > 135 else CAT_PINK_DARK), 255)
            # Cool fur & outline ramp
            elif luma < 26:
                opx[x, y] = (*CAT_OUTLINE, 255)
            elif luma < 40:
                opx[x, y] = (*CAT_FUR_DARK, 255)
            elif luma < 58:
                opx[x, y] = (*CAT_FUR_MID, 255)
            else:
                opx[x, y] = (*CAT_FUR_LIGHT, 255)

    # Remove stray EYE_WHITE or PINK pixels outside real eye/ear-nose regions
    eye_tones = {CAT_EYE_DARK, CAT_EYE_MID, CAT_EYE_BRIGHT}
    fur_tones = {CAT_FUR_DARK, CAT_FUR_MID, CAT_FUR_LIGHT}
    for y in range(h):
        for x in range(w):
            rgb = opx[x, y][:3]
            if rgb == CAT_EYE_WHITE:
                near_eye = any(
                    0 <= x + dx < w and 0 <= y + dy < h and opx[x + dx, y + dy][:3] in eye_tones
                    for dy in range(-2, 3)
                    for dx in range(-2, 3)
                )
                if not near_eye:
                    opx[x, y] = (0, 0, 0, 0)
            elif rgb in (CAT_PINK_DARK, CAT_PINK_LIGHT):
                # Pink never belongs directly adjacent to amber eyes
                near_eye = any(
                    0 <= x + dx < w and 0 <= y + dy < h and opx[x + dx, y + dy][:3] in eye_tones
                    for dy in range(-1, 2)
                    for dx in range(-1, 2)
                )
                if near_eye:
                    opx[x, y] = (*CAT_FUR_MID, 255)

    # Despeckle interior fur tones (2 passes) so fur shading is smooth & clean
    for _ in range(2):
        updates: list[tuple[int, int, tuple[int, int, int]]] = []
        for y in range(1, h - 1):
            for x in range(1, w - 1):
                rgb = opx[x, y][:3]
                if rgb not in fur_tones:
                    continue
                neigh = [
                    opx[x + dx, y + dy][:3]
                    for dy in (-1, 0, 1)
                    for dx in (-1, 0, 1)
                    if not (dx == 0 and dy == 0) and opx[x + dx, y + dy][:3] in fur_tones
                ]
                if not neigh:
                    continue
                same_cnt = sum(1 for n in neigh if n == rgb)
                if same_cnt < 2:
                    maj = Counter(neigh).most_common(1)[0][0]
                    updates.append((x, y, maj))
        for x, y, maj in updates:
            opx[x, y] = (*maj, 255)

    # Remove isolated 1px alpha dust
    for y in range(h):
        for x in range(w):
            if opx[x, y][3] == 0:
                continue
            adj = sum(
                1
                for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1))
                if 0 <= x + dx < w and 0 <= y + dy < h and opx[x + dx, y + dy][3] > 0
            )
            if adj == 0:
                opx[x, y] = (0, 0, 0, 0)

    return out


def build_roam_atlas(raw_path: Path, out_path: Path) -> Image.Image:
    rgba = remove_bg_and_shadow(Image.open(raw_path), tol=46)
    grid = extract_roam_grid(rgba)

    max_w = max(spr.width for row in grid for spr in row)
    max_h = max(spr.height for row in grid for spr in row)
    # Uniform pixel pitch so all 24 sprites share identical art-pixel density and fit 78x84
    pitch = max(max_w / 78.0, max_h / 84.0)

    baseline_y = ROAM_CELL_H - 4  # y = 92
    atlas = Image.new("RGBA", (ROAM_CELL_W * 6, ROAM_CELL_H * 4), (0, 0, 0, 0))

    for r_idx in range(4):
        for c_idx in range(6):
            sampled = sample_native_grid(grid[r_idx][c_idx], pitch)
            allow_low_pink = (r_idx, c_idx) in {(2, 4), (2, 5)}
            spr = quantize_roam_hue_strict(sampled, allow_low_pink=allow_low_pink)
            bbox = spr.getbbox()
            if bbox:
                spr = spr.crop(bbox)
            if (r_idx, c_idx) == (2, 3):
                spr = spr.transpose(Image.Transpose.FLIP_LEFT_RIGHT)

            cell = Image.new("RGBA", (ROAM_CELL_W, ROAM_CELL_H), (0, 0, 0, 0))
            x = (ROAM_CELL_W - spr.width) // 2
            if (r_idx, c_idx) in {(2, 4), (2, 5)}:
                y = (ROAM_CELL_H - spr.height) // 2
            elif (r_idx, c_idx) in {(3, 1), (3, 2), (3, 4)}:
                y = baseline_y - spr.height - 8
            else:
                y = baseline_y - spr.height
            cell.paste(spr, (x, max(0, y)), spr)
            atlas.paste(cell, (c_idx * ROAM_CELL_W, r_idx * ROAM_CELL_H))

    out_path.parent.mkdir(parents=True, exist_ok=True)
    atlas.save(out_path, optimize=True)
    print(f"[OK] Saved {out_path} ({atlas.size}, {out_path.stat().st_size:,} bytes)")
    return atlas


# =============================================================================
# REVIEW SHEET GENERATOR (for user inspection before Rust integration)
# =============================================================================


def swap_cat_img(img: Image.Image, skin_name: str) -> Image.Image:
    table = SKIN_SWAPS[skin_name]
    if not table:
        return img.copy()
    out = img.copy()
    px = out.load()
    w, h = out.size
    for y in range(h):
        for x in range(w):
            r, g, b, a = px[x, y]
            if a > 0 and (r, g, b) in table:
                px[x, y] = (*table[(r, g, b)], a)
    return out


def swap_kb_img(img: Image.Image, theme_name: str) -> Image.Image:
    table = KB_SWAPS[theme_name]
    if not table:
        return img.copy()
    out = img.copy()
    px = out.load()
    w, h = out.size
    for y in range(h):
        for x in range(w):
            if y == 107 and 21 <= x <= 128:
                continue
            r, g, b, a = px[x, y]
            if a > 0:
                in_kb = 18 <= x <= 131 and 72 <= y <= 108
                if (in_kb, (r, g, b)) in table:
                    px[x, y] = (*table[(in_kb, (r, g, b))], a)
    return out


def draw_sim_desk_eyes(cell: Image.Image, hunting: bool = False, music: bool = False) -> None:
    px = cell.load()
    for ex in (61, 89):
        ey = 35
        if music:
            for ox, oy in [(-3, 1), (-2, 0), (-1, 0), (0, 0), (1, 0), (2, 0), (3, 1)]:
                px[ex + ox, ey + oy] = (*CAT_OUTLINE, 255)
            for bx in (51, 95):
                for dx in range(4):
                    px[bx + dx, 39] = (*CAT_PINK_LIGHT, 255)
                    px[bx + dx, 40] = (*CAT_PINK_LIGHT, 255)
        elif hunting:
            for dy in range(-3, 4):
                for dx in range(-3, 4):
                    if (abs(dx) == 3 and abs(dy) >= 2) or (abs(dx) >= 2 and abs(dy) == 3):
                        continue
                    col = CAT_EYE_MID if (dy == 3 or (dy == 2 and abs(dx) >= 2)) else CAT_OUTLINE
                    px[ex + dx, ey + dy] = (*col, 255)
            px[ex, ey + 1] = (*CAT_EYE_DARK, 255)
            px[ex - 1, ey - 1] = (*CAT_EYE_WHITE, 255)
            px[ex, ey - 1] = (*CAT_EYE_WHITE, 255)
            px[ex + 1, ey + 1] = (*CAT_EYE_BLUE, 255)
        else:
            for dx in range(-2, 3):
                px[ex + dx, ey - 3] = (*CAT_OUTLINE, 255)
            px[ex - 3, ey - 2] = (*CAT_OUTLINE, 255)
            px[ex + 3, ey - 2] = (*CAT_OUTLINE, 255)
            for dy in range(-1, 3):
                for dx in range(-3, 4):
                    if dy == 2 and abs(dx) == 3:
                        continue
                    col = CAT_EYE_DARK if (abs(dx) == 3 or (dy == 2 and abs(dx) == 2)) else (CAT_EYE_MID if dy <= 0 else CAT_EYE_BRIGHT)
                    px[ex + dx, ey + dy] = (*col, 255)
            for py in range(ey - 1, ey + 2):
                px[ex, py] = (*CAT_OUTLINE, 255)
            px[ex - 2, ey - 1] = (*CAT_EYE_WHITE, 255)
            px[ex - 1, ey - 1] = (*CAT_EYE_WHITE, 255)


def make_checker_bg(w: int, h: int) -> Image.Image:
    bg = Image.new("RGBA", (w, h), (236, 240, 246, 255))
    draw = ImageDraw.Draw(bg)
    # Bottom half dark slate for dark-wallpaper verification
    draw.rectangle([0, h // 2, w, h], fill=(30, 34, 44, 255))
    return bg


def generate_review_sheets(desk_atlas: Image.Image, roam_atlas: Image.Image, dirs: list[Path]) -> None:
    def save_all(img: Image.Image, name: str) -> None:
        for d in dirs:
            d.mkdir(parents=True, exist_ok=True)
            img.save(d / name)

    def crop_desk(col: int, row: int) -> Image.Image:
        return desk_atlas.crop((col * DESK_CELL_W, row * DESK_CELL_H, (col + 1) * DESK_CELL_W, (row + 1) * DESK_CELL_H))

    def crop_roam(col: int, row: int) -> Image.Image:
        return roam_atlas.crop((col * ROAM_CELL_W, row * ROAM_CELL_H, (col + 1) * ROAM_CELL_W, (row + 1) * ROAM_CELL_H))

    # 1. review_desk_atlas.png (5x5 @ 2x)
    sheet1 = Image.new("RGBA", (DESK_CELL_W * 2 * 5, DESK_CELL_H * 2 * 5), (36, 40, 52, 255))
    d1 = ImageDraw.Draw(sheet1)
    d1.rectangle([0, 0, sheet1.width, sheet1.height // 2], fill=(236, 240, 246, 255))
    for r in range(5):
        for c in range(5):
            cell = crop_desk(c, r).resize((DESK_CELL_W * 2, DESK_CELL_H * 2), Image.Resampling.NEAREST)
            sheet1.paste(cell, (c * DESK_CELL_W * 2, r * DESK_CELL_H * 2), cell)
            d1.rectangle([c * DESK_CELL_W * 2, r * DESK_CELL_H * 2, (c + 1) * DESK_CELL_W * 2 - 1, (r + 1) * DESK_CELL_H * 2 - 1], outline=(130, 140, 160, 120))
    save_all(sheet1, "review_desk_atlas.png")

    # 2. review_desk_composed.png (4x3 grid of composed Desk states/skins/accessories @ 2x)
    cases = [
        ("Idle", 1, 0, 0, 0, None, None, "Black", "Dark", True, False, False),
        ("Typing Outer", 1, 2, 2, 0, None, None, "Black", "Dark", True, False, False),
        ("Paw Mid", 1, 1, 1, 0, None, None, "Black", "Dark", True, False, False),
        ("HalfBlink", 2, 0, 0, 0, None, None, "Black", "Dark", False, False, False),
        ("Dozing", 3, 0, 0, 0, None, None, "Black", "Dark", False, False, False),
        ("Hunting", 4, 0, 0, 0, None, None, "Black", "Dark", False, True, False),
        ("Music", 1, 0, 0, 0, (0, 3), None, "Black", "Dark", False, False, True),
        ("Glasses+Mug", 1, 0, 0, 0, (1, 3), (0, 4), "White", "RetroBeige", True, False, False),
        ("Bow+Lamp", 1, 0, 0, 0, (2, 3), (2, 4), "Orange", "Pastel", True, False, False),
        ("Beanie+Plant", 1, 2, 3, 0, (3, 3), (1, 4), "Siamese", "Dark", True, False, False),
        ("Crown+Cactus", 1, 0, 0, 0, (4, 3), (3, 4), "Calico", "Pastel", True, False, False),
        ("DarkBgCheck", 1, 3, 3, 0, (0, 3), (0, 4), "Orange", "Dark", False, False, True),
    ]
    cw2, ch2 = DESK_CELL_W * 2, DESK_CELL_H * 2
    sheet2 = make_checker_bg(cw2 * 4, ch2 * 3)
    d2 = ImageDraw.Draw(sheet2)
    for idx, (label, bcol, lp, rp, _, acc, prop, skin, kb_theme, draw_open_eyes, hunt, music) in enumerate(cases):
        gx, gy = (idx % 4) * cw2, (idx // 4) * ch2
        comp = Image.new("RGBA", (DESK_CELL_W, DESK_CELL_H), (0, 0, 0, 0))
        body = swap_cat_img(crop_desk(bcol, 0), skin)
        comp.paste(body, (0, 0), body)
        if draw_open_eyes:
            draw_sim_desk_eyes(comp, hunting=False, music=False)
        elif hunt:
            draw_sim_desk_eyes(comp, hunting=True, music=False)
        elif music:
            draw_sim_desk_eyes(comp, hunting=False, music=True)
        if acc:
            aimg = crop_desk(*acc)
            comp.paste(aimg, (0, 0), aimg)
        bg_cell = swap_kb_img(crop_desk(0, 0), kb_theme)
        comp.paste(bg_cell, (0, 0), bg_cell)
        if prop:
            pimg = crop_desk(*prop)
            comp.paste(pimg, (0, 0), pimg)
        lp_img = swap_cat_img(crop_desk(lp, 1), skin)
        rp_img = swap_cat_img(crop_desk(rp, 2), skin)
        comp.paste(lp_img, (0, 0), lp_img)
        comp.paste(rp_img, (0, 0), rp_img)
        up = comp.resize((cw2, ch2), Image.Resampling.NEAREST)
        sheet2.paste(up, (gx, gy), up)
        txt_col = (240, 244, 252, 255) if gy >= sheet2.height // 2 else (24, 28, 36, 255)
        d2.text((gx + 10, gy + 8), label, fill=txt_col)
    save_all(sheet2, "review_desk_composed.png")

    # 3. review_roam_24poses.png (6x4 @ 2x)
    rw2, rh2 = ROAM_CELL_W * 2, ROAM_CELL_H * 2
    sheet3 = make_checker_bg(rw2 * 6, rh2 * 4)
    d3 = ImageDraw.Draw(sheet3)
    labels_24 = [
        ["Walk 0", "Walk 1", "Walk 2", "Walk 3", "Walk 4", "Walk 5"],
        ["Groom 0", "Groom 1", "Groom 2", "Groom 3", "Sit 0", "Sit 1"],
        ["Loaf 0", "Loaf 1", "Sleep 0", "Sleep 1", "Dragged 0", "Dragged 1"],
        ["Jump 0", "Jump 1", "Jump 2", "Pounce 0", "Pounce 1", "Pounce 2"],
    ]
    for r in range(4):
        for c in range(6):
            cell = crop_roam(c, r).resize((rw2, rh2), Image.Resampling.NEAREST)
            gx, gy = c * rw2, r * rh2
            sheet3.paste(cell, (gx, gy), cell)
            txt_col = (240, 244, 252, 255) if r >= 2 else (24, 28, 36, 255)
            d3.text((gx + 8, gy + 6), labels_24[r][c], fill=txt_col)
    save_all(sheet3, "review_roam_24poses.png")

    # 4. review_roam_skins.png (8 key poses x 4 skins @ 2x)
    sample_cells = [(0, 0), (2, 1), (4, 1), (0, 2), (2, 2), (4, 2), (1, 3), (4, 3)]
    skins = ["Orange", "White", "Siamese", "Calico"]
    sheet4 = make_checker_bg(rw2 * len(sample_cells), rh2 * len(skins))
    d4 = ImageDraw.Draw(sheet4)
    for si, sk in enumerate(skins):
        for ci, (c, r) in enumerate(sample_cells):
            cell = swap_cat_img(crop_roam(c, r), sk).resize((rw2, rh2), Image.Resampling.NEAREST)
            gx, gy = ci * rw2, si * rh2
            sheet4.paste(cell, (gx, gy), cell)
            if ci == 0:
                txt_col = (240, 244, 252, 255) if si >= 2 else (24, 28, 36, 255)
                d4.text((gx + 8, gy + 6), sk, fill=txt_col)
    save_all(sheet4, "review_roam_skins.png")

    # 5. Focused 3x head test strip (Typing Outer Black, Idle Black, Idle Orange)
    cw3, ch3 = DESK_CELL_W * 3, DESK_CELL_H * 3
    test_strip = Image.new("RGBA", (cw3 * 3, ch3), (236, 240, 246, 255))
    dt = ImageDraw.Draw(test_strip)
    for idx, (lbl, lp, rp, sk) in enumerate([
        ("Typing Outer (Black)", 2, 2, "Black"),
        ("Idle (Black)", 0, 0, "Black"),
        ("Idle (Orange)", 0, 0, "Orange"),
    ]):
        comp = Image.new("RGBA", (DESK_CELL_W, DESK_CELL_H), (0, 0, 0, 0))
        body = swap_cat_img(crop_desk(1, 0), sk)
        comp.paste(body, (0, 0), body)
        draw_sim_desk_eyes(comp, hunting=False, music=False)
        bg_cell = crop_desk(0, 0)
        comp.paste(bg_cell, (0, 0), bg_cell)
        lp_img = swap_cat_img(crop_desk(lp, 1), sk)
        rp_img = swap_cat_img(crop_desk(rp, 2), sk)
        comp.paste(lp_img, (0, 0), lp_img)
        comp.paste(rp_img, (0, 0), rp_img)
        up = comp.resize((cw3, ch3), Image.Resampling.NEAREST)
        test_strip.paste(up, (idx * cw3, 0), up)
        dt.text((idx * cw3 + 12, 10), lbl, fill=(24, 28, 36, 255))
    save_all(test_strip, "review_desk_head_test.png")
    print(f"[OK] Saved 5 review sheets to {[str(d) for d in dirs]}")


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--raw-roam", type=Path, default=Path("ref/raw_roam.png"))
    parser.add_argument("--out-dir", type=Path, default=Path("assets/sprites"))
    parser.add_argument("--review-dir", type=Path, default=None)
    parser.add_argument("--desk-only", action="store_true", help="Only rebuild desk.png and reuse existing roam.png")
    args = parser.parse_args()

    desk_atlas = build_desk_atlas(args.out_dir / "desk.png")
    roam_path = args.out_dir / "roam.png"
    if args.desk_only and roam_path.exists():
        roam_atlas = Image.open(roam_path).convert("RGBA")
    else:
        roam_atlas = build_roam_atlas(args.raw_roam, roam_path)
    review_dirs = [Path("out")]
    if args.review_dir is not None:
        review_dirs.append(args.review_dir)
    generate_review_sheets(desk_atlas, roam_atlas, review_dirs)


if __name__ == "__main__":
    main()
