"""Slices raw AI-generated JPG sheets into crisp, aligned RGBA pixel sprite sheets.

Outputs:
  assets/sprites/desk.png (3x2 cells, 104x84 px each -> 312x168 px)
  assets/sprites/roam.png (5x2 cells, 64x80 px each -> 320x160 px)
"""

from collections import Counter, deque
from pathlib import Path
from PIL import Image

DESK_SRC = Path(
    r"C:\Users\minhm\.gemini\antigravity\brain\01ca3963-24e1-4705-a77a-e6aa7d0d49bc\desk_raw_1796669224029.jpg"
)
ROAM_SRC = Path(
    r"C:\Users\minhm\.gemini\antigravity\brain\01ca3963-24e1-4705-a77a-e6aa7d0d49bc\roam_raw_final_1796669261665.jpg"
)

OUT_DIR = Path("assets/sprites")


def is_bg_magenta(r: int, g: int, b: int) -> bool:
    return r > 115 and b > 115 and (min(r, b) - g) > 45


def remove_magenta_flood(cell: Image.Image) -> Image.Image:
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

    # Also clear any enclosed magenta pockets (e.g. between chin/paws or under tail)
    for y in range(h):
        for x in range(w):
            r, g, b, a = px[x, y]
            if a > 0 and r > 135 and b > 135 and (min(r, b) - g) > 55:
                px[x, y] = (0, 0, 0, 0)

    # Clean up 1-2px JPEG magenta fringe adjacent to transparent background
    for _ in range(2):
        to_clear: list[tuple[int, int]] = []
        for y in range(1, h - 1):
            for x in range(1, w - 1):
                r, g, b, a = px[x, y]
                if a == 0:
                    continue
                has_trans = (
                    px[x - 1, y][3] == 0
                    or px[x + 1, y][3] == 0
                    or px[x, y - 1][3] == 0
                    or px[x, y + 1][3] == 0
                )
                if not has_trans:
                    continue
                if min(r, b) - g > 30 and (r > 95 or b > 95):
                    to_clear.append((x, y))
                elif min(r, b) - g > 14:
                    # Despill purple fringe on dark outline
                    nr = min(r, g + 10)
                    nb = min(b, g + 14)
                    px[x, y] = (nr, g, nb, a)
        for x, y in to_clear:
            px[x, y] = (0, 0, 0, 0)

    return rgba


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


def downsample_crisp(img: Image.Image, target_w: int, target_h: int) -> Image.Image:
    """Block-mode downsample to preserve sharp pixel-art clusters without blur."""
    sw, sh = img.size
    src = img.load()
    out = Image.new("RGBA", (target_w, target_h), (0, 0, 0, 0))
    dst = out.load()

    for ty in range(target_h):
        y0 = int(ty * sh / target_h)
        y1 = max(y0 + 1, int((ty + 1) * sh / target_h))
        for tx in range(target_w):
            x0 = int(tx * sw / target_w)
            x1 = max(x0 + 1, int((tx + 1) * sw / target_w))
            opaque: list[tuple[int, int, int]] = []
            total = 0
            for y in range(y0, min(y1, sh)):
                for x in range(x0, min(x1, sw)):
                    r, g, b, a = src[x, y]
                    total += 1
                    if a > 128:
                        opaque.append((r, g, b))
            if len(opaque) * 2 >= total and opaque:
                # Bucket colors slightly to pick the dominant pixel cluster color (no JPEG noise)
                buckets = Counter((r // 8 * 8, g // 8 * 8, b // 8 * 8) for r, g, b in opaque)
                top_bucket = buckets.most_common(1)[0][0]
                matching = [
                    c
                    for c in opaque
                    if (c[0] // 8 * 8, c[1] // 8 * 8, c[2] // 8 * 8) == top_bucket
                ]
                mr = sum(c[0] for c in matching) // len(matching)
                mg = sum(c[1] for c in matching) // len(matching)
                mb = sum(c[2] for c in matching) // len(matching)
                dst[tx, ty] = (mr, mg, mb, 255)
    return out


def build_desk() -> None:
    src = Image.open(DESK_SRC).convert("RGB")
    w, h = src.size
    cols, rows = 3, 2
    cw, ch = w // cols, h // rows
    cell_w, cell_h = 104, 84
    sheet = Image.new("RGBA", (cell_w * cols, cell_h * rows), (0, 0, 0, 0))

    # Scale factor from raw pixels to native pixel art: ~4.0x
    scale = 4.0
    for r in range(rows):
        for c in range(cols):
            raw_cell = src.crop((c * cw, r * ch, (c + 1) * cw, (r + 1) * ch))
            clean = remove_magenta_flood(raw_cell)
            bx0, by0, bx1, by1 = opaque_bbox(clean)
            cropped = clean.crop((bx0, by0, bx1, by1))
            nw = max(1, round((bx1 - bx0) / scale))
            nh = max(1, round((by1 - by0) / scale))
            pix = downsample_crisp(cropped, nw, nh)

            # Align every desk frame identically by its keyboard/mouse bottom-center!
            ox = c * cell_w + (cell_w - nw) // 2
            oy = r * cell_h + (cell_h - 2 - nh)
            sheet.paste(pix, (ox, oy), pix)

    sheet.save(OUT_DIR / "desk.png")
    print(f"Saved {OUT_DIR / 'desk.png'} ({sheet.size})")


def build_roam() -> None:
    src = Image.open(ROAM_SRC).convert("RGB")
    w, h = src.size
    cols, rows = 5, 2
    cw, ch = w // cols, h // rows
    cell_w, cell_h = 64, 80
    sheet = Image.new("RGBA", (cell_w * cols, cell_h * rows), (0, 0, 0, 0))

    # 4.35x fits even the tall dangling cat cleanly inside 80px height
    scale = 4.35
    for r in range(rows):
        for c in range(cols):
            raw_cell = src.crop((c * cw, r * ch, (c + 1) * cw, (r + 1) * ch))
            clean = remove_magenta_flood(raw_cell)
            bx0, by0, bx1, by1 = opaque_bbox(clean)
            cropped = clean.crop((bx0, by0, bx1, by1))
            nw = max(1, round((bx1 - bx0) / scale))
            nh = max(1, round((by1 - by0) / scale))
            pix = downsample_crisp(cropped, nw, nh)

            ox = c * cell_w + (cell_w - nw) // 2
            if r == 1 and c == 4:
                # Dragged dangling cat: center vertically
                oy = r * cell_h + (cell_h - nh) // 2
            else:
                # Ground-aligned at y = cell_h - 4
                oy = r * cell_h + (cell_h - 4 - nh)
            sheet.paste(pix, (ox, oy), pix)

    sheet.save(OUT_DIR / "roam.png")
    print(f"Saved {OUT_DIR / 'roam.png'} ({sheet.size})")


if __name__ == "__main__":
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    build_desk()
    build_roam()
