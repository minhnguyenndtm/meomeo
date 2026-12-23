import argparse
import logging
import sys
from pathlib import Path
from PIL import Image

logger = logging.getLogger(__name__)


def _rgba_pixels(image: Image.Image):
    # Pillow 14 deprecates Image.getdata() in favor of get_flattened_data().
    getter = getattr(image, "get_flattened_data", None)
    return list(getter() if getter is not None else image.getdata())


def process_image(input_path: Path, output_dir: Path, chroma_key: tuple[int, int, int] | None):
    try:
        image = Image.open(input_path)
        if image.mode != "RGBA":
            image = image.convert("RGBA")
    except Exception as e:
        logger.error(f"Error opening image: {e}")
        raise OSError(f"Error opening image: {e}") from e

    # Chroma key removal
    if chroma_key:
        lower_r, lower_g, lower_b = chroma_key
        upper_r = min(255, lower_r + 10)
        upper_g = min(255, lower_g + 10)
        upper_b = min(255, lower_b + 10)

        pixels = _rgba_pixels(image)
        new_pixels = []
        for (r, g, b, a) in pixels:
            if (lower_r <= r <= upper_r) and (lower_g <= g <= upper_g) and (lower_b <= b <= upper_b):
                new_pixels.append((r, g, b, 0))  # Remove alpha
            else:
                new_pixels.append((r, g, b, a))
        image.putdata(new_pixels)

    # Despill (simplified)
    width, height = image.size
    pixels = image.load()
    for y in range(height):
        for x in range(width):
            current = pixels[x, y]
            if current[3] < 255:  # Only process non-opaque pixels
                has_opaque = False
                # Check 8 neighbors
                for dx in (-1, 0, 1):
                    for dy in (-1, 0, 1):
                        if dx == 0 and dy == 0:
                            continue
                        nx, ny = x + dx, y + dy
                        if 0 <= nx < width and 0 <= ny < height:
                            neighbor = pixels[nx, ny]
                            if neighbor[3] == 255:
                                has_opaque = True
                                break
                    if has_opaque:
                        break
                if has_opaque:
                    # Darken RGB by 15% for visual separation
                    new_r = int(current[0] * 0.85)
                    new_g = int(current[1] * 0.85)
                    new_b = int(current[2] * 0.85)
                    pixels[x, y] = (new_r, new_g, new_b, current[3])

    return image


def generate_exports(
    image: Image.Image,
    output_dir: Path,
    scales: list[int],
    base_name: str | None = None,
):
    if base_name is None:
        base_name = Path(getattr(image, "filename", "") or "frame_pack").stem
    for scale in scales:
        scaled = image.resize(
            (int(image.width * scale), int(image.height * scale)),
            Image.Resampling.NEAREST,
        )
        scaled_path = output_dir / f"processed_{scale}x_{base_name}.png"
        scaled.save(scaled_path)
        logger.info(f"Generated {scale}x export: {scaled_path}")


def qa_report(image: Image.Image) -> dict:
    pixels = _rgba_pixels(image)
    total_pixels = len(pixels)

    if total_pixels == 0:
        blank_ratio = 0.0
        ghost_alpha_count = 0
        clipping_found = False
        drag_anchor_count = 0
    else:
        blank_count = sum(1 for pixel in pixels if pixel[3] == 0)
        blank_ratio = blank_count / total_pixels
        ghost_alpha_count = sum(1 for pixel in pixels if 1 <= pixel[3] < 16)
        max_channel = max(pixel[0] for pixel in pixels)
        clipping_found = max_channel > 255
        drag_anchor_count = sum(1 for pixel in pixels if pixel[:3] == (255, 0, 255))

    report = {
        "blank_ratio": blank_ratio,
        "ghost_alpha_count": ghost_alpha_count,
        "clipping_found": clipping_found,
        "drag_anchor_count": drag_anchor_count,
        "width": image.width,
        "height": image.height,
    }

    logger.info(f"QA Report - Blank Ratio: {blank_ratio:.2%}")
    logger.info(f"QA Report - Ghost Alpha: {ghost_alpha_count} pixels")
    logger.info(f"QA Report - Clipping Detected: {clipping_found}")
    logger.info(f"QA Report - DRAG Anchors: {drag_anchor_count}")
    logger.info(f"QA Report - Size: {image.width}x{image.height}")

    return report


def main():
    logging.basicConfig(
        level=logging.INFO,
        format="%(asctime)s [%(levelname)s] %(message)s",
        handlers=[logging.StreamHandler()],
    )

    parser = argparse.ArgumentParser(description="Frame Pack Processor")
    parser.add_argument("--in", dest="input", type=Path, required=True, help="Input PNG")
    parser.add_argument("--out", dest="output", type=Path, required=True, help="Output directory")
    parser.add_argument("--chroma-key",
                        nargs=3,
                        type=int,
                        metavar=("R", "G", "B"),
                        help="Chroma key lower bounds (RGB)")
    parser.add_argument("--1x", dest="scale_1x", action="store_true", help="Export 1x")
    parser.add_argument("--2x", dest="scale_2x", action="store_true", help="Export 2x")
    parser.add_argument("--4x", dest="scale_4x", action="store_true", help="Export 4x")
    parser.add_argument("--qa", action="store_true", help="Generate QA report")
    args = parser.parse_args()

    output_dir = args.output
    output_dir.mkdir(parents=True, exist_ok=True)

    try:
        processed_image = process_image(args.input, output_dir, args.chroma_key)
    except OSError:
        sys.exit(1)

    # Save main processed image
    processed_path = output_dir / f"processed_{args.input.stem}.png"
    processed_image.save(processed_path)
    logger.info(f"Main processed image saved: {processed_path}")

    # Generate scaled exports
    scales = []
    if args.scale_1x:
        scales.append(1)
    if args.scale_2x:
        scales.append(2)
    if args.scale_4x:
        scales.append(4)
    if scales:
        generate_exports(processed_image, output_dir, scales, base_name=args.input.stem)

    # QA Report
    if args.qa:
        qa_report(processed_image)


if __name__ == "__main__":
    main()
