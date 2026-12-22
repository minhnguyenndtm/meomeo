import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from PIL import Image

SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

from process_frame_pack import generate_exports, process_image, qa_report

SCRIPT_PATH = SCRIPT_DIR / "process_frame_pack.py"


class TestProcessFramePack(unittest.TestCase):
    def test_chroma_key_removes_background_and_despills_edge(self):
        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            input_path = tmp_path / "frame.png"

            image = Image.new("RGBA", (5, 3), (0, 255, 0, 255))
            image.putpixel((1, 1), (200, 100, 50, 255))  # opaque subject
            image.putpixel((2, 1), (200, 100, 50, 128))  # translucent edge
            image.putpixel((3, 1), (220, 110, 60, 255))  # opaque subject
            image.save(input_path)

            processed = process_image(input_path, tmp_path, (0, 255, 0))

            self.assertEqual(processed.getpixel((0, 0))[3], 0)
            self.assertEqual(processed.getpixel((4, 2))[3], 0)
            self.assertEqual(processed.getpixel((1, 1)), (200, 100, 50, 255))
            self.assertEqual(processed.getpixel((2, 1)), (170, 85, 42, 128))

    def test_generate_exports_1x_2x_4x_hidpi_dimensions(self):
        with tempfile.TemporaryDirectory() as tmp:
            out_dir = Path(tmp)
            image = Image.new("RGBA", (4, 3), (10, 20, 30, 255))

            generate_exports(image, out_dir, [1, 2, 4], base_name="frame")

            for scale in (1, 2, 4):
                export_path = out_dir / f"processed_{scale}x_frame.png"
                self.assertTrue(export_path.is_file(), f"Missing export: {export_path}")
                with Image.open(export_path) as exported:
                    self.assertEqual(exported.size, (4 * scale, 3 * scale))

    def test_qa_report_counts_blank_ghost_alpha_and_drag_anchors(self):
        image = Image.new("RGBA", (5, 1), (0, 0, 0, 255))
        image.putpixel((0, 0), (0, 0, 0, 0))  # blank
        image.putpixel((1, 0), (10, 20, 30, 8))  # ghost alpha
        image.putpixel((2, 0), (200, 100, 50, 255))  # opaque
        image.putpixel((3, 0), (255, 0, 255, 255))  # magenta drag anchor
        image.putpixel((4, 0), (1, 2, 3, 255))  # opaque

        report = qa_report(image)

        self.assertEqual(
            report,
            {
                "blank_ratio": 0.2,
                "ghost_alpha_count": 1,
                "clipping_found": False,
                "drag_anchor_count": 1,
                "width": 5,
                "height": 1,
            },
        )

    def test_corrupt_or_missing_input_raises_and_cli_exits_nonzero(self):
        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            missing_path = tmp_path / "missing.png"
            corrupt_path = tmp_path / "corrupt.png"
            corrupt_path.write_bytes(b"not a valid png")
            out_dir = tmp_path / "out"

            with self.assertRaises(OSError):
                process_image(missing_path, out_dir, None)

            with self.assertRaises(OSError):
                process_image(corrupt_path, out_dir, None)

            result = subprocess.run(
                [
                    sys.executable,
                    str(SCRIPT_PATH),
                    "--in",
                    str(corrupt_path),
                    "--out",
                    str(out_dir),
                ],
                capture_output=True,
                text=True,
            )
            self.assertNotEqual(result.returncode, 0)

    def test_unicode_and_space_paths_end_to_end(self):
        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            input_dir = tmp_path / "thư mục ảnh"
            input_dir.mkdir(parents=True, exist_ok=True)
            input_rel = Path("thư mục ảnh") / "mèo con.png"
            output_rel = Path("out_qa")

            image = Image.new("RGBA", (4, 4), (0, 255, 0, 255))
            image.putpixel((1, 1), (200, 100, 50, 255))
            image.putpixel((2, 1), (200, 100, 50, 128))
            image.save(tmp_path / input_rel)

            env = os.environ.copy()
            env["PYTHONIOENCODING"] = "utf-8"
            result = subprocess.run(
                [
                    sys.executable,
                    str(SCRIPT_PATH),
                    "--in",
                    str(input_rel),
                    "--out",
                    str(output_rel),
                    "--chroma-key",
                    "0",
                    "255",
                    "0",
                    "--1x",
                    "--2x",
                    "--qa",
                ],
                cwd=str(tmp_path),
                env=env,
                capture_output=True,
                text=True,
                encoding="utf-8",
                errors="replace",
            )

            self.assertEqual(result.returncode, 0, result.stderr)

            out_dir = tmp_path / output_rel
            self.assertTrue((out_dir / "processed_mèo con.png").is_file())
            self.assertTrue((out_dir / "processed_1x_mèo con.png").is_file())
            self.assertTrue((out_dir / "processed_2x_mèo con.png").is_file())


if __name__ == "__main__":
    unittest.main()
