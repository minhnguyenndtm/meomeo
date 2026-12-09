"""Generates crisp, palette-quantized pixel art sprite sheets.

Outputs:
  assets/sprites/desk.png (4x5 layered atlas, 100x80 px per cell -> 400x400 px)
  assets/sprites/roam.png (5x2 cells, 56x64 px each -> 280x128 px)
"""

import argparse
from collections import deque
from pathlib import Path
from statistics import median
from PIL import Image, ImageDraw

DESK_SRC = Path(
    r"C:\Users\minhm\.gemini\antigravity\brain\01ca3963-24e1-4705-a77a-e6aa7d0d49bc\desk_raw_1796669224029.jpg"
)
ROAM_SRC = Path(
    r"C:\Users\minhm\.gemini\antigravity\brain\01ca3963-24e1-4705-a77a-e6aa7d0d49bc\roam_raw_final_1796669261665.jpg"
)
OUT_DIR = Path("assets/sprites")

# Master cat palette (distinct RGBs so Rust palette-swap is an exact lookup)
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

# Master desk prop palette (distinct RGBs from cat pixels)
DESK_OUTLINE = (18, 20, 26)
PAD_DARK = (52, 56, 70)
PAD_MID = (72, 78, 94)
KB_SHADOW = (112, 120, 138)
KB_MID = (174, 182, 198)
KB_LIGHT = (222, 228, 238)
KB_WHITE = (248, 250, 255)


def is_bg_magenta(r: int, g: int, b: int) -> bool:
    return r > 115 and b > 115 and (min(r, b) - g) > 45


def remove_magenta(cell: Image.Image) -> Image.Image:
    rgba = cell.convert("RGBA")
    w, h = rgba.size
    px = rgba.load()
    visited = bytearray(w * h)
    q: deque[tuple[int, int]] = deque()

    def try_push(x: int, y: int) -> None:
        idx = y * w + x
        if not visited[idx]:
            r, g, b, _ = px[x, y]
            if is_bg_magenta(r, g, b):
                visited[idx] = 1
                q.append((x, y))

    for x in range(w):
        try_push(x, 0)
        try_push(x, h - 1)
    for y in range(h):
        try_push(0, y)
        try_push(w - 1, y)

    while q:
        x, y = q.popleft()
        px[x, y] = (0, 0, 0, 0)
        for nx, ny in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)):
            if 0 <= nx < w and 0 <= ny < h:
                try_push(nx, ny)

    # Clear enclosed magenta pockets (chin/paws/tail)
    for y in range(h):
        for x in range(w):
            r, g, b, a = px[x, y]
            if a > 0 and r > 135 and b > 135 and (min(r, b) - g) > 55:
                px[x, y] = (0, 0, 0, 0)

    # Clean 1-2px magenta JPEG fringe
    for _ in range(2):
        to_clear: list[tuple[int, int]] = []
        for y in range(1, h - 1):
            for x in range(1, w - 1):
                r, g, b, a = px[x, y]
                if a == 0:
                    continue
                if (
                    px[x - 1, y][3] == 0
                    or px[x + 1, y][3] == 0
                    or px[x, y - 1][3] == 0
                    or px[x, y + 1][3] == 0
                ):
                    if min(r, b) - g > 28 and (r > 90 or b > 90):
                        to_clear.append((x, y))
                    elif min(r, b) - g > 12:
                        px[x, y] = (min(r, g + 8), g, min(b, g + 12), a)
        for x, y in to_clear:
            px[x, y] = (0, 0, 0, 0)
    return rgba


def fit_axis_grid(energy: list[int], p_min: float, p_max: float) -> tuple[float, float]:
    n = len(energy)
    best = (-1.0, p_min, 0.0)
    steps = int(round((p_max - p_min) / 0.02)) + 1
    for i in range(steps):
        p = p_min + i * 0.02
        o = 0.0
        while o < p:
            s = 0.0
            k = 0
            while True:
                idx = int(round(o + k * p))
                if idx >= n:
                    break
                s += energy[idx]
                k += 1
            if s > best[0]:
                best = (s, p, o)
            o += 0.25
    return best[1], best[2]


def recover_cell_grid(raw_rgb: Image.Image, clean_rgba: Image.Image, p_min: float, p_max: float) -> Image.Image:
    w, h = raw_rgb.size
    rpx = raw_rgb.load()
    dx = [0] * w
    dy = [0] * h
    for y in range(1, h):
        for x in range(1, w):
            dx[x] += (
                abs(rpx[x, y][0] - rpx[x - 1, y][0])
                + abs(rpx[x, y][1] - rpx[x - 1, y][1])
                + abs(rpx[x, y][2] - rpx[x - 1, y][2])
            )
            dy[y] += (
                abs(rpx[x, y][0] - rpx[x, y - 1][0])
                + abs(rpx[x, y][1] - rpx[x, y - 1][1])
                + abs(rpx[x, y][2] - rpx[x, y - 1][2])
            )

    px_fit, ox = fit_axis_grid(dx, p_min, p_max)
    py_fit, oy = fit_axis_grid(dy, p_min, p_max)

    gw = int((w - ox) // px_fit)
    gh = int((h - oy) // py_fit)
    cpx = clean_rgba.load()
    out = Image.new("RGBA", (gw, gh), (0, 0, 0, 0))
    opx = out.load()

    for gy in range(gh):
        fy0 = oy + gy * py_fit
        fy1 = fy0 + py_fit
        # Inner 50% core avoids JPEG boundary blur
        sy0 = max(0, int(round(fy0 + py_fit * 0.22)))
        sy1 = min(h, max(sy0 + 1, int(round(fy1 - py_fit * 0.22))))
        for gx in range(gw):
            fx0 = ox + gx * px_fit
            fx1 = fx0 + px_fit
            sx0 = max(0, int(round(fx0 + px_fit * 0.22)))
            sx1 = min(w, max(sx0 + 1, int(round(fx1 - px_fit * 0.22))))

            rs, gs, bs = [], [], []
            total = 0
            for y in range(sy0, sy1):
                for x in range(sx0, sx1):
                    r, g, b, a = cpx[x, y]
                    total += 1
                    if a > 128:
                        rs.append(r)
                        gs.append(g)
                        bs.append(b)
            if total > 0 and len(rs) * 2 >= total:
                opx[gx, gy] = (int(median(rs)), int(median(gs)), int(median(bs)), 255)

    return out


def opaque_bbox(img: Image.Image) -> tuple[int, int, int, int]:
    px = img.load()
    w, h = img.size
    xs, ys = [], []
    for y in range(h):
        for x in range(w):
            if px[x, y][3] > 0:
                xs.append(x)
                ys.append(y)
    if not xs:
        return (0, 0, 1, 1)
    return (min(xs), min(ys), max(xs) + 1, max(ys) + 1)


def quantize_cat_pixel(r: int, g: int, b: int) -> tuple[int, int, int]:
    luma = 0.299 * r + 0.587 * g + 0.114 * b

    # Bright white catchlights
    if r > 205 and g > 205 and b > 205:
        return CAT_EYE_WHITE
    # Cool blue-white boba eye sparkle
    if b > r + 16 and luma > 125:
        return CAT_EYE_BLUE
    # Pink inner ears / nose / tongue (high blue relative to yellow/amber)
    if r > g + 16 and b + 14 >= g and b > 65 and luma > 78:
        return CAT_PINK_LIGHT if luma > 132 else CAT_PINK_DARK
    # Warm golden-amber eyes
    if r >= b + 16 and g >= b + 6 and luma > 38:
        if luma > 155:
            return CAT_EYE_BRIGHT
        if luma > 95:
            return CAT_EYE_MID
        return CAT_EYE_DARK
    # Outline + fur ramp
    if luma < 24:
        return CAT_OUTLINE
    if luma < 38:
        return CAT_FUR_DARK
    if luma < 56:
        return CAT_FUR_MID
    return CAT_FUR_LIGHT


def quantize_desk_pixel(r: int, g: int, b: int) -> tuple[int, int, int]:
    luma = 0.299 * r + 0.587 * g + 0.114 * b
    if luma < 30:
        return DESK_OUTLINE
    if luma < 64:
        return PAD_DARK
    if luma < 96:
        return PAD_MID
    if luma < 150:
        return KB_SHADOW
    if luma < 200:
        return KB_MID
    if luma < 236:
        return KB_LIGHT
    return KB_WHITE


def color_dist(a: tuple[int, int, int], b: tuple[int, int, int]) -> int:
    return abs(a[0] - b[0]) + abs(a[1] - b[1]) + abs(a[2] - b[2])


# Non-cat keyboard RGB underglow colors (distinct from all cat palette RGBs)
RGB_CYAN = (72, 212, 248)
RGB_MAGENTA = (232, 92, 208)
RGB_YELLOW = (244, 212, 84)
RGB_GREEN = (92, 224, 136)


def desk_edge_y(_x: int) -> int:
    return 45


def add_outline(img: Image.Image, outline_rgb: tuple[int, int, int], thickness: int = 1) -> Image.Image:
    w, h = img.size
    src = img.load()
    out = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    dst = out.load()

    offsets = [
        (dx, dy)
        for dy in range(-thickness, thickness + 1)
        for dx in range(-thickness, thickness + 1)
        if not (dx == 0 and dy == 0) and (dx * dx + dy * dy <= thickness * thickness + 1)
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


def point_in_poly(x: float, y: float, poly: list[tuple[float, float]]) -> bool:
    inside = False
    n = len(poly)
    j = n - 1
    for i in range(n):
        xi, yi = poly[i]
        xj, yj = poly[j]
        if ((yi > y) != (yj > y)) and (x < (xj - xi) * (y - yi) / (yj - yi + 1e-9) + xi):
            inside = not inside
        j = i
    return inside


def make_desk_bg_cell() -> Image.Image:
    cell_w, cell_h = 100, 80
    img = Image.new("RGBA", (cell_w, cell_h), (0, 0, 0, 0))
    px = img.load()

    # 1. Clean horizontal desk surface (x = 4..95) parallel to the cat (no mouse)
    for x in range(4, cell_w - 4):
        ey = desk_edge_y(x)
        for y in range(ey, cell_h - 1):
            if y <= ey + 1:
                px[x, y] = (*DESK_OUTLINE, 255)
            elif x == 4 or x == cell_w - 5:
                px[x, y] = (*DESK_OUTLINE, 255)
            elif y >= cell_h - 3:
                px[x, y] = (*DESK_OUTLINE, 255) if y == cell_h - 2 else (*KB_SHADOW, 255)
            elif y >= cell_h - 6:
                px[x, y] = (*KB_LIGHT, 255)
            else:
                px[x, y] = (*KB_WHITE, 255)

    # 2. Large centered horizontal mechanical keyboard directly in front of the cat (x = 12..88, y = 48..74)
    kb_x0, kb_y0, kb_x1, kb_y1 = 12, 48, 88, 74
    for y in range(kb_y0, kb_y1 + 1):
        for x in range(kb_x0, kb_x1 + 1):
            is_corner = (x in (kb_x0, kb_x1)) and (y in (kb_y0, kb_y1))
            if is_corner:
                continue
            is_border = (
                x == kb_x0
                or x == kb_x1
                or y == kb_y0
                or y == kb_y1
                or ((x in (kb_x0 + 1, kb_x1 - 1)) and (y in (kb_y0 + 1, kb_y1 - 1)))
            )
            px[x, y] = (*DESK_OUTLINE, 255) if is_border else (*PAD_DARK, 255)

    # RGB underglow strip along lower front skirt (y = 73)
    rgb_cycle = [RGB_CYAN, RGB_GREEN, RGB_YELLOW, RGB_MAGENTA]
    for i, x in enumerate(range(kb_x0 + 2, kb_x1 - 1)):
        px[x, kb_y1 - 1] = (*rgb_cycle[(i // 5) % len(rgb_cycle)], 255)

    # 5 integer-aligned rows of crisp mechanical keycaps rotated 180 deg for the cat's
    # physical perspective (cat sits behind desk facing viewer; inner width = 73 px: x = 14..86).
    # Top-down pixel-art lighting is preserved (highlight on top, darker bevel on bottom).
    rows_spec = [
        # Row 1 (top, closest to cat paws): Spacebar row (mirrored L<->R)
        (50, [5, 5, 6, 6, 26, 6, 6, 6], -1),
        # Row 2: Shift row (mirrored L<->R: wider RShift left, 10 keys, LShift right)
        (54, [12] + [4] * 10 + [10], -1),
        # Row 3: Caps/Enter row (mirrored L<->R: bright white Enter left, 11 keys, Caps Lock right)
        (58, [10] + [4] * 11 + [7], 0),
        # Row 4: Tab row (mirrored L<->R: Backslash left, 12 keys, Tab right)
        (62, [6] + [4] * 12 + [6], -1),
        # Row 5 (bottom, closest to RGB strip): Esc/Number row (mirrored L<->R: Backspace bottom-left, 12 keys, bright white Esc bottom-right)
        (66, [8] + [4] * 12 + [4], 13),
    ]
    for ry, widths, accent_idx in rows_spec:
        cx = 14
        for idx, kw in enumerate(widths):
            is_accent = idx == accent_idx
            for kx in range(cx, cx + kw):
                px[kx, ry] = (*KB_WHITE, 255) if is_accent else (*KB_LIGHT, 255)
                px[kx, ry + 1] = (*KB_WHITE, 255) if is_accent else (*KB_MID, 255)
                px[kx, ry + 2] = (*KB_MID, 255) if is_accent else (*KB_SHADOW, 255)
            cx += kw + 1

    return img


def make_cat_body_cell(dx_shift: int = 0, dy_shift: int = 0, dozing: bool = False, hunting: bool = False) -> Image.Image:
    cell_w, cell_h = 100, 80
    fill = Image.new("RGBA", (cell_w, cell_h), (0, 0, 0, 0))
    draw = ImageDraw.Draw(fill)

    cx = 50 + dx_shift
    top_y = 14 + dy_shift
    perk = 2 if hunting else 0

    # Symmetric ears
    l_ear = [(cx - 21, top_y + 9), (cx - 15, top_y - 7 - perk), (cx - 4, top_y + 2)]
    r_ear = [(cx + 21, top_y + 9), (cx + 15, top_y - 7 - perk), (cx + 4, top_y + 2)]
    draw.polygon(l_ear, fill=(*CAT_FUR_MID, 255))
    draw.polygon(r_ear, fill=(*CAT_FUR_MID, 255))

    # Rounded dome head/body peeking over the horizontal desk edge
    draw.ellipse([cx - 26, top_y, cx + 26, top_y + 46], fill=(*CAT_FUR_MID, 255))
    draw.rectangle([cx - 26, top_y + 22, cx + 26, 48], fill=(*CAT_FUR_MID, 255))

    fpx = fill.load()
    for x in range(cell_w):
        ey = desk_edge_y(x)
        for y in range(ey, cell_h):
            fpx[x, y] = (0, 0, 0, 0)

    # Fur shading (top highlight + lower edge shadow)
    for y in range(cell_h):
        for x in range(cell_w):
            if fpx[x, y][3] == 0:
                continue
            ey = desk_edge_y(x)
            dist_top = y - top_y
            if dist_top <= 6 and abs(x - cx) < 17:
                fpx[x, y] = (*CAT_FUR_LIGHT, 255)
            elif y >= ey - 4:
                fpx[x, y] = (*CAT_FUR_DARK, 255)

    # Symmetric inner pink ears
    draw.polygon([(cx - 17, top_y + 7), (cx - 14, top_y - 2 - perk), (cx - 8, top_y + 3)], fill=(*CAT_PINK_DARK, 255))
    draw.polygon([(cx - 15, top_y + 6), (cx - 14, top_y - perk), (cx - 10, top_y + 4)], fill=(*CAT_PINK_LIGHT, 255))
    draw.polygon([(cx + 17, top_y + 7), (cx + 14, top_y - 2 - perk), (cx + 8, top_y + 3)], fill=(*CAT_PINK_DARK, 255))
    draw.polygon([(cx + 15, top_y + 6), (cx + 14, top_y - perk), (cx + 10, top_y + 4)], fill=(*CAT_PINK_LIGHT, 255))

    for x in range(cell_w):
        ey = desk_edge_y(x)
        for y in range(ey, cell_h):
            fpx[x, y] = (0, 0, 0, 0)

    outlined = add_outline(fill, CAT_OUTLINE, 2)
    opx = outlined.load()
    for x in range(cell_w):
        ey = desk_edge_y(x)
        for y in range(ey, cell_h):
            opx[x, y] = (0, 0, 0, 0)

    # Symmetric :3 mouth & tiny pink nose
    my = 32 + dy_shift
    opx[cx - 1, my] = (*CAT_PINK_LIGHT, 255)
    opx[cx, my] = (*CAT_PINK_LIGHT, 255)
    for px_m, py_m in [
        (cx - 4, my + 2),
        (cx - 3, my + 3),
        (cx - 2, my + 3),
        (cx - 1, my + 2),
        (cx, my + 2),
        (cx + 1, my + 3),
        (cx + 2, my + 3),
        (cx + 3, my + 2),
    ]:
        if 0 <= px_m < cell_w and 0 <= py_m < desk_edge_y(px_m):
            opx[px_m, py_m] = (*CAT_OUTLINE, 255)

    if dozing:
        for ex in (cx - 11, cx + 11):
            for ox_e, oy_e in [(-2, 0), (-1, 1), (0, 1), (1, 1), (2, 0)]:
                opx[ex + ox_e, my - 2 + oy_e] = (*CAT_OUTLINE, 255)

    return outlined


def strip_top_seam_outline(img: Image.Image, seam_y: int) -> None:
    """Removes horizontal outline pixels at the attachment seam so paws merge cleanly."""
    px = img.load()
    w, h = img.size
    for y in range(max(0, seam_y - 2), min(h, seam_y + 2)):
        for x in range(w):
            if px[x, y][:3] == CAT_OUTLINE and y + 2 < h and px[x, y + 2][:3] != CAT_OUTLINE and px[x, y + 2][3] > 0:
                px[x, y] = (0, 0, 0, 0)


def make_paw_cell(kind: str) -> Image.Image:
    cell_w, cell_h = 100, 80
    fill = Image.new("RGBA", (cell_w, cell_h), (0, 0, 0, 0))
    draw = ImageDraw.Draw(fill)

    if kind == "left_raised":
        # Short chubby paw raised above left side of keyboard showing pink toe beans
        draw.ellipse([23, 33, 35, 46], fill=(*CAT_FUR_LIGHT, 255))
        draw.rectangle([23, 40, 35, 45], fill=(*CAT_FUR_MID, 255))
        out = add_outline(fill, CAT_OUTLINE, 2)
        opx = out.load()
        for x in range(cell_w):
            for y in range(desk_edge_y(x) + 1, cell_h):
                opx[x, y] = (0, 0, 0, 0)
        for bx, by in [(28, 41), (29, 41), (30, 41), (28, 42), (29, 42), (30, 42)]:
            opx[bx, by] = (*CAT_PINK_LIGHT, 255)
        for bx, by in [(26, 38), (29, 37), (32, 38)]:
            opx[bx, by] = (*CAT_PINK_DARK, 255)
            opx[bx, by + 1] = (*CAT_PINK_LIGHT, 255)
        return out
    elif kind == "left_slap_outer":
        # Short chubby bongo-cat paw slapping straight down onto outer-left keys (cx = 29)
        draw.rectangle([24, 43, 34, 51], fill=(*CAT_FUR_MID, 255))
        draw.ellipse([23, 46, 35, 56], fill=(*CAT_FUR_LIGHT, 255))
        out = add_outline(fill, CAT_OUTLINE, 2)
        strip_top_seam_outline(out, 43)
        return out
    elif kind == "left_slap_inner":
        # Short chubby bongo-cat paw slapping straight down onto inner-left keys (cx = 38)
        draw.rectangle([33, 43, 43, 51], fill=(*CAT_FUR_MID, 255))
        draw.ellipse([32, 46, 44, 56], fill=(*CAT_FUR_LIGHT, 255))
        out = add_outline(fill, CAT_OUTLINE, 2)
        strip_top_seam_outline(out, 43)
        return out
    elif kind == "right_raised":
        # Symmetric short chubby paw raised above right side of keyboard showing pink toe beans
        draw.ellipse([65, 33, 77, 46], fill=(*CAT_FUR_LIGHT, 255))
        draw.rectangle([65, 40, 77, 45], fill=(*CAT_FUR_MID, 255))
        out = add_outline(fill, CAT_OUTLINE, 2)
        opx = out.load()
        for x in range(cell_w):
            for y in range(desk_edge_y(x) + 1, cell_h):
                opx[x, y] = (0, 0, 0, 0)
        for bx, by in [(70, 41), (71, 41), (72, 41), (70, 42), (71, 42), (72, 42)]:
            opx[bx, by] = (*CAT_PINK_LIGHT, 255)
        for bx, by in [(68, 38), (71, 37), (74, 38)]:
            opx[bx, by] = (*CAT_PINK_DARK, 255)
            opx[bx, by + 1] = (*CAT_PINK_LIGHT, 255)
        return out
    elif kind == "right_slap_inner":
        # Short chubby bongo-cat paw slapping straight down onto inner-right keys (cx = 62)
        draw.rectangle([57, 43, 67, 51], fill=(*CAT_FUR_MID, 255))
        draw.ellipse([56, 46, 68, 56], fill=(*CAT_FUR_LIGHT, 255))
        out = add_outline(fill, CAT_OUTLINE, 2)
        strip_top_seam_outline(out, 43)
        return out
    elif kind == "right_slap_outer":
        # Short chubby bongo-cat paw slapping straight down onto outer-right keys (cx = 71)
        draw.rectangle([66, 43, 76, 51], fill=(*CAT_FUR_MID, 255))
        draw.ellipse([65, 46, 77, 56], fill=(*CAT_FUR_LIGHT, 255))
        out = add_outline(fill, CAT_OUTLINE, 2)
        strip_top_seam_outline(out, 43)
        return out

    return add_outline(fill, CAT_OUTLINE, 2)


def verify_paw_mirror_symmetry(left_img: Image.Image, right_img: Image.Image, axis_x: int = 50) -> None:
    w, h = left_img.size
    assert right_img.size == (w, h)
    lpx = left_img.load()
    rpx = right_img.load()
    for y in range(h):
        assert lpx[0, y][3] == 0 and rpx[0, y][3] == 0, f"column 0 must be transparent at y={y}"
        for x in range(1, w):
            mx = 2 * axis_x - x
            if lpx[x, y] != rpx[mx, y]:
                raise AssertionError(
                    f"paw mirror mismatch at ({x}, {y}) vs ({mx}, {y}): {lpx[x, y]} != {rpx[mx, y]}"
                )


def make_headphones_cell() -> Image.Image:
    """Draws dark + RGB-LED over-ear headphones aligned to centered cat head (cx=50, top_y=14)."""
    cell_w, cell_h = 100, 80
    fill = Image.new("RGBA", (cell_w, cell_h), (0, 0, 0, 0))
    fpx = fill.load()

    cx, cy = 50.0, 23.0
    # 1. Over-ear headband arch above ears & head
    for y in range(2, 26):
        for x in range(19, 82):
            dx = x - cx
            dy = y - cy
            outer = (dx / 28.5) ** 2 + (dy / 19.0) ** 2
            inner = (dx / 24.5) ** 2 + (dy / 15.0) ** 2
            if outer <= 1.0 and inner >= 1.0:
                if outer > 0.86:
                    fpx[x, y] = (*PAD_MID, 255)
                else:
                    fpx[x, y] = (*PAD_DARK, 255)

    # 2. Left & right earcups hugging head sides (y = 21..33)
    draw = ImageDraw.Draw(fill)
    draw.rounded_rectangle([20, 21, 27, 33], radius=2, fill=(*PAD_DARK, 255))
    draw.rounded_rectangle([73, 21, 80, 33], radius=2, fill=(*PAD_DARK, 255))

    out = add_outline(fill, DESK_OUTLINE, 1)
    opx = out.load()

    # 3. Crisp cyan LED strip along top headband & cyan/magenta earcup LEDs (non-cat colors)
    for x in range(24, 77):
        dx = x - cx
        # Follow band centerline
        y_mid = round(cy - 17.0 * max(0.0, 1.0 - (dx / 26.5) ** 2) ** 0.5)
        if 3 <= y_mid <= 23:
            opx[x, y_mid] = (*RGB_CYAN, 255) if abs(dx) < 20 else (*RGB_MAGENTA, 255)

    # Left earcup LED accents
    for y in range(24, 31):
        opx[21, y] = (*RGB_CYAN, 255)
        opx[25, y] = (*PAD_MID, 255)
    for y in range(26, 29):
        opx[23, y] = (*RGB_MAGENTA, 255)

    # Right earcup LED accents
    for y in range(24, 31):
        opx[78, y] = (*RGB_CYAN, 255)
        opx[74, y] = (*PAD_MID, 255)
    for y in range(26, 29):
        opx[76, y] = (*RGB_MAGENTA, 255)

    return out


def make_glasses_cell() -> Image.Image:
    """Draws pixel sunglasses aligned to centered cat eyes (y = 27..33)."""
    cell_w, cell_h = 100, 80
    img = Image.new("RGBA", (cell_w, cell_h), (0, 0, 0, 0))
    px = img.load()

    # Frame outline & dark lenses over left (34..45) and right (55..66) eyes
    for lx0, lx1 in [(34, 44), (55, 65)]:
        for y in range(27, 34):
            for x in range(lx0, lx1 + 1):
                if (x in (lx0, lx1)) and (y in (27, 33)):
                    continue
                is_rim = x == lx0 or x == lx1 or y == 27 or y == 33
                px[x, y] = (*DESK_OUTLINE, 255) if is_rim else (*PAD_DARK, 255)
        # Glint diagonal
        px[lx0 + 2, 29] = (*RGB_CYAN, 255)
        px[lx0 + 3, 29] = (*KB_WHITE, 255)
        px[lx0 + 2, 30] = (*RGB_CYAN, 255)

    # Bridge & temples
    for x in range(45, 55):
        px[x, 29] = (*DESK_OUTLINE, 255)
    for x in range(27, 34):
        px[x, 29] = (*DESK_OUTLINE, 255)
    for x in range(66, 73):
        px[x, 29] = (*DESK_OUTLINE, 255)
    return img


def make_bow_cell() -> Image.Image:
    """Draws a cute pixel ribbon bow beside viewer-right ear (x = 57..69, y = 11..19)."""
    cell_w, cell_h = 100, 80
    fill = Image.new("RGBA", (cell_w, cell_h), (0, 0, 0, 0))
    draw = ImageDraw.Draw(fill)
    bow_dark = (182, 48, 86)
    bow_light = (242, 98, 138)
    draw.polygon([(58, 12), (63, 15), (58, 18)], fill=(*bow_light, 255))
    draw.polygon([(69, 12), (64, 15), (69, 18)], fill=(*bow_light, 255))
    draw.rectangle([62, 14, 65, 16], fill=(*bow_dark, 255))
    return add_outline(fill, DESK_OUTLINE, 1)


def make_beanie_cell() -> Image.Image:
    """Draws a cozy knit beanie sitting between/above cat ears (x = 34..66, y = 6..19)."""
    cell_w, cell_h = 100, 80
    fill = Image.new("RGBA", (cell_w, cell_h), (0, 0, 0, 0))
    draw = ImageDraw.Draw(fill)
    knit_mid = (206, 76, 86)
    knit_dark = (152, 48, 58)
    knit_cuff = (238, 126, 134)
    # Pom-pom
    draw.ellipse([47, 4, 53, 9], fill=(*KB_WHITE, 255))
    # Dome
    draw.chord([36, 7, 64, 24], start=180, end=360, fill=(*knit_mid, 255))
    # Ribbed cuff
    draw.rectangle([35, 14, 65, 17], fill=(*knit_cuff, 255))
    px = fill.load()
    for x in range(37, 64, 3):
        px[x, 15] = (*knit_dark, 255)
        px[x, 16] = (*knit_dark, 255)
    return add_outline(fill, DESK_OUTLINE, 1)


def make_coffee_mug_cell() -> Image.Image:
    """Draws a tiny pixel coffee mug on the clear right desk corner (x = 84..94, y = 37..47)."""
    cell_w, cell_h = 100, 80
    fill = Image.new("RGBA", (cell_w, cell_h), (0, 0, 0, 0))
    draw = ImageDraw.Draw(fill)
    mug_body = (242, 236, 224)
    mug_shade = (196, 186, 172)
    coffee = (118, 72, 44)
    draw.rectangle([85, 38, 92, 46], fill=(*mug_body, 255))
    draw.rectangle([90, 38, 92, 46], fill=(*mug_shade, 255))
    draw.rectangle([86, 38, 91, 39], fill=(*coffee, 255))
    draw.rectangle([93, 40, 94, 44], fill=(*mug_shade, 255))
    out = add_outline(fill, DESK_OUTLINE, 1)
    opx = out.load()
    for sx, sy in [(87, 34), (88, 33), (90, 35), (90, 33)]:
        opx[sx, sy] = (*KB_WHITE, 210)
    return out


def make_mini_plant_cell() -> Image.Image:
    """Draws a tiny pixel succulent in a terracotta pot on the right desk corner (x = 84..94, y = 34..47)."""
    cell_w, cell_h = 100, 80
    fill = Image.new("RGBA", (cell_w, cell_h), (0, 0, 0, 0))
    draw = ImageDraw.Draw(fill)
    pot = (196, 102, 62)
    pot_rim = (224, 132, 88)
    leaf_dark = (54, 148, 86)
    leaf_light = (92, 224, 136)
    draw.rectangle([86, 42, 92, 46], fill=(*pot, 255))
    draw.rectangle([85, 40, 93, 42], fill=(*pot_rim, 255))
    draw.ellipse([85, 35, 89, 40], fill=(*leaf_dark, 255))
    draw.ellipse([89, 35, 93, 40], fill=(*leaf_dark, 255))
    draw.ellipse([87, 33, 91, 39], fill=(*leaf_light, 255))
    return add_outline(fill, DESK_OUTLINE, 1)


def make_crown_cell() -> Image.Image:
    """Draws a tiny 3-peak golden pixel crown centered on the cat head (cx=50, y=7..15)."""
    cell_w, cell_h = 100, 80
    fill = Image.new("RGBA", (cell_w, cell_h), (0, 0, 0, 0))
    px = fill.load()

    gold_light = (245, 197, 66)
    gold_dark = (201, 138, 27)
    ruby = (228, 66, 86)

    # Crown base band (x=44..55, y=12..14)
    for y in range(12, 15):
        for x in range(44, 56):
            px[x, y] = (*gold_dark, 255) if y == 14 or x >= 54 else (*gold_light, 255)

    # 3 peaks: left (44..46), center (49..50, taller), right (53..55)
    for x in (44, 45, 54, 55):
        px[x, 10] = (*gold_light, 255)
        px[x, 11] = (*gold_light, 255)
    px[44, 9] = (*gold_light, 255)
    px[55, 9] = (*gold_light, 255)

    for y in range(8, 12):
        px[49, y] = (*gold_light, 255)
        px[50, y] = (*gold_light, 255)
    px[48, 11] = (*gold_dark, 255)
    px[51, 11] = (*gold_dark, 255)

    # Center ruby gem
    px[49, 13] = (*ruby, 255)
    px[50, 13] = (*ruby, 255)

    return add_outline(fill, DESK_OUTLINE, 1)


def make_desk_lamp_cell() -> Image.Image:
    """Draws a small pixel desk lamp on the right desk corner (x=84..95, y=28..47)."""
    cell_w, cell_h = 100, 80
    fill = Image.new("RGBA", (cell_w, cell_h), (0, 0, 0, 0))
    px = fill.load()

    metal_dark = (58, 64, 78)
    metal_mid = (102, 110, 128)
    shade_warm = (218, 168, 72)
    shade_light = (245, 206, 112)
    bulb = (255, 244, 186)

    # Base (x=87..94, y=45..46)
    for x in range(87, 95):
        px[x, 45] = (*metal_mid, 255)
        px[x, 46] = (*metal_dark, 255)

    # Stem (x=92..93, y=34..44)
    for y in range(34, 45):
        px[92, y] = (*metal_mid, 255)
        px[93, y] = (*metal_dark, 255)

    # Angled arm (x=88..93, y=31..34)
    px[91, 33] = (*metal_mid, 255)
    px[90, 32] = (*metal_mid, 255)
    px[89, 31] = (*metal_mid, 255)
    px[88, 31] = (*metal_dark, 255)

    # Lamp shade (x=84..91, y=29..34)
    for x in range(86, 91):
        px[x, 30] = (*shade_light, 255)
        px[x, 31] = (*shade_warm, 255)
    for x in range(85, 91):
        px[x, 32] = (*shade_light, 255)
        px[x, 33] = (*shade_warm, 255)
    for x in range(85, 90):
        px[x, 34] = (*bulb, 255)

    out = add_outline(fill, DESK_OUTLINE, 1)
    opx = out.load()
    # Soft warm 1-2px glow under shade
    glow = (255, 238, 156, 175)
    for gx, gy in [(86, 36), (87, 36), (88, 36), (86, 37), (87, 37)]:
        if opx[gx, gy][3] == 0:
            opx[gx, gy] = glow
    return out


def make_cactus_cell() -> Image.Image:
    """Draws a pixel cactus in a terracotta pot on the right desk corner (x=85..94, y=32..47)."""
    cell_w, cell_h = 100, 80
    fill = Image.new("RGBA", (cell_w, cell_h), (0, 0, 0, 0))
    draw = ImageDraw.Draw(fill)

    pot = (196, 102, 62)
    pot_rim = (224, 132, 88)
    cactus_dark = (54, 148, 86)
    cactus_light = (92, 224, 136)
    flower = (242, 98, 138)

    # Terracotta pot
    draw.rectangle([86, 42, 92, 46], fill=(*pot, 255))
    draw.rectangle([85, 40, 93, 42], fill=(*pot_rim, 255))

    # Main cactus trunk
    draw.rectangle([88, 34, 90, 40], fill=(*cactus_light, 255))
    px = fill.load()
    px[90, 35] = (*cactus_dark, 255)
    px[90, 37] = (*cactus_dark, 255)
    px[90, 39] = (*cactus_dark, 255)

    # Left & right arms
    px[86, 36] = (*cactus_light, 255)
    px[86, 37] = (*cactus_dark, 255)
    px[87, 37] = (*cactus_dark, 255)
    px[92, 35] = (*cactus_light, 255)
    px[92, 36] = (*cactus_dark, 255)
    px[91, 36] = (*cactus_dark, 255)

    # Tiny pink flower bud on top
    px[89, 32] = (*flower, 255)
    px[89, 33] = (*flower, 255)

    return add_outline(fill, DESK_OUTLINE, 1)


def build_desk() -> None:
    cols, rows = 4, 5
    cell_w, cell_h = 100, 80
    sheet = Image.new("RGBA", (cell_w * cols, cell_h * rows), (0, 0, 0, 0))

    cells = {
        (0, 0): make_desk_bg_cell(),
        (1, 0): make_cat_body_cell(0, 0, dozing=False, hunting=False),
        (2, 0): make_cat_body_cell(0, 2, dozing=True, hunting=False),
        (3, 0): make_cat_body_cell(2, 2, dozing=False, hunting=True),
        (0, 1): make_glasses_cell(),
        (1, 1): make_bow_cell(),
        (2, 1): make_paw_cell("left_raised"),
        (3, 1): make_paw_cell("left_slap_outer"),
        (0, 2): make_paw_cell("right_raised"),
        (1, 2): make_paw_cell("right_slap_inner"),
        (2, 2): make_paw_cell("right_slap_outer"),
        (3, 2): make_headphones_cell(),
        (0, 3): make_beanie_cell(),
        (1, 3): make_coffee_mug_cell(),
        (2, 3): make_mini_plant_cell(),
        (3, 3): make_paw_cell("left_slap_inner"),
        (0, 4): make_crown_cell(),
        (1, 4): make_desk_lamp_cell(),
        (2, 4): make_cactus_cell(),
    }

    verify_paw_mirror_symmetry(cells[(2, 1)], cells[(0, 2)])
    verify_paw_mirror_symmetry(cells[(3, 1)], cells[(2, 2)])
    verify_paw_mirror_symmetry(cells[(3, 3)], cells[(1, 2)])

    for (c, r), cell in cells.items():
        sheet.paste(cell, (c * cell_w, r * cell_h), cell)

    sheet.save(OUT_DIR / "desk.png")
    print(f"Saved {OUT_DIR / 'desk.png'} ({sheet.size})")


def build_roam() -> None:
    src = Image.open(ROAM_SRC).convert("RGB")
    w, h = src.size
    cols, rows = 5, 2
    cw, ch = w // cols, h // rows
    cell_w, cell_h = 56, 64
    sheet = Image.new("RGBA", (cell_w * cols, cell_h * rows), (0, 0, 0, 0))

    for r in range(rows):
        for c in range(cols):
            raw_cell = src.crop((c * cw, r * ch, (c + 1) * cw, (r + 1) * ch))
            clean = remove_magenta(raw_cell)
            grid = recover_cell_grid(raw_cell, clean, 5.40, 6.10)
            bx0, by0, bx1, by1 = opaque_bbox(grid)
            cropped = grid.crop((bx0, by0, bx1, by1))
            nw, nh = cropped.size
            cpx = cropped.load()
            for y in range(nh):
                for x in range(nw):
                    pr, pg, pb, pa = cpx[x, y]
                    if pa > 0:
                        qr, qg, qb = quantize_cat_pixel(pr, pg, pb)
                        cpx[x, y] = (qr, qg, qb, 255)

            ox = c * cell_w + (cell_w - nw) // 2
            if r == 1 and c == 4:
                oy = r * cell_h + (cell_h - nh) // 2
            else:
                oy = r * cell_h + (cell_h - 3 - nh)
            sheet.paste(cropped, (ox, oy), cropped)

    sheet.save(OUT_DIR / "roam.png")
    print(f"Saved {OUT_DIR / 'roam.png'} ({sheet.size})")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="Build MeoMeo sprite sheets.")
    parser.add_argument("--desk-only", action="store_true", help="Only rebuild assets/sprites/desk.png")
    parser.add_argument("--all", action="store_true", help="Rebuild both desk.png and roam.png")
    args = parser.parse_args()

    OUT_DIR.mkdir(parents=True, exist_ok=True)
    build_desk()
    if args.all or (not args.desk_only and ROAM_SRC.exists()):
        build_roam()
