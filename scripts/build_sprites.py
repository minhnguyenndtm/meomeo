"""Extracts crisp, grid-locked, palette-quantized pixel art sprite sheets.

Outputs:
  assets/sprites/desk.png (3x2 cells, 100x80 px each -> 300x160 px)
  assets/sprites/roam.png (5x2 cells, 56x64 px each -> 280x128 px)
"""

from collections import deque
from pathlib import Path
from statistics import median
from PIL import Image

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


def build_desk() -> None:
    src = Image.open(DESK_SRC).convert("RGB")
    w, h = src.size
    cols, rows = 3, 2
    cw, ch = w // cols, h // rows
    cell_w, cell_h = 100, 80
    sheet = Image.new("RGBA", (cell_w * cols, cell_h * rows), (0, 0, 0, 0))

    # Recover all 6 cells at true ~4.24 grid
    cells: list[tuple[int, int, Image.Image]] = []
    for r in range(rows):
        for c in range(cols):
            raw_cell = src.crop((c * cw, r * ch, (c + 1) * cw, (r + 1) * ch))
            clean = remove_magenta(raw_cell)
            grid = recover_cell_grid(raw_cell, clean, 4.00, 4.50)
            bx0, by0, bx1, by1 = opaque_bbox(grid)
            cropped = grid.crop((bx0, by0, bx1, by1))
            cells.append((r, c, cropped))

    # Place cell(0,0) first as the clean desk reference inside a cell_w x cell_h buffer
    _, _, empty_desk = cells[0]
    ew, eh = empty_desk.size
    desk_ref = Image.new("RGBA", (cell_w, cell_h), (0, 0, 0, 0))
    ref_ox = (cell_w - ew) // 2
    ref_oy = cell_h - 2 - eh
    desk_ref.paste(empty_desk, (ref_ox, ref_oy), empty_desk)
    ref_px = desk_ref.load()

    for r, c, cropped in cells:
        nw, nh = cropped.size
        buf = Image.new("RGBA", (cell_w, cell_h), (0, 0, 0, 0))
        ox = (cell_w - nw) // 2
        oy = cell_h - 2 - nh
        buf.paste(cropped, (ox, oy), cropped)
        bpx = buf.load()

        for y in range(cell_h):
            for x in range(cell_w):
                pr, pg, pb, pa = bpx[x, y]
                if pa == 0:
                    continue
                if r == 0 and c == 0:
                    qr, qg, qb = quantize_desk_pixel(pr, pg, pb)
                    bpx[x, y] = (qr, qg, qb, 255)
                    continue

                # Check if this pixel belongs to the uncovered keyboard/mousepad from cell(0,0)
                is_desk_prop = False
                if y >= cell_h - eh - 2:
                    for dy in (-2, -1, 0, 1, 2):
                        ny = y + dy
                        if not (0 <= ny < cell_h):
                            continue
                        for dx in (-2, -1, 0, 1, 2):
                            nx = x + dx
                            if not (0 <= nx < cell_w):
                                continue
                            rr, rg, rb, ra = ref_px[nx, ny]
                            if ra > 0:
                                ref_luma = 0.299 * rr + 0.587 * rg + 0.114 * rb
                                thresh = 98 if ref_luma > 105 else 68
                                if color_dist((pr, pg, pb), (rr, rg, rb)) < thresh:
                                    is_desk_prop = True
                                    break
                        if is_desk_prop:
                            break

                if is_desk_prop:
                    qr, qg, qb = quantize_desk_pixel(pr, pg, pb)
                else:
                    qr, qg, qb = quantize_cat_pixel(pr, pg, pb)
                bpx[x, y] = (qr, qg, qb, 255)

        sheet.paste(buf, (c * cell_w, r * cell_h), buf)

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
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    build_desk()
    build_roam()
