from __future__ import annotations

import sys
import tempfile
import unittest
from pathlib import Path


SCRIPTS_DIR = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS_DIR))

from check_markdown_links import check_files, extract_links  # noqa: E402


class MarkdownLinkCheckTests(unittest.TestCase):
    def test_extracts_inline_image_and_reference_links(self) -> None:
        links = extract_links(
            "[guide](docs/guide.md#setup)\n"
            "![diagram](images/flow.svg)\n"
            "[reference]: <docs/reference.md>\n"
        )

        self.assertEqual(
            [(link.line, link.target) for link in links],
            [
                (1, "docs/guide.md#setup"),
                (2, "images/flow.svg"),
                (3, "<docs/reference.md>"),
            ],
        )

    def test_ignores_external_fragment_and_code_links(self) -> None:
        links = extract_links(
            "[external](https://example.com/missing)\n"
            "[anchor](#local)\n"
            "`[inline](missing-inline.md)`\n"
            "```\n"
            "[fenced](missing-fenced.md)\n"
            "```\n"
        )

        self.assertEqual(
            [(link.line, link.target) for link in links],
            [(1, "https://example.com/missing"), (2, "#local")],
        )

    def test_reports_missing_and_escaping_targets(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            docs = root / "docs"
            docs.mkdir()
            source = docs / "guide.md"
            source.write_text(
                "[missing](missing.md)\n[escape](../../outside.md)\n",
                encoding="utf-8",
            )

            problems, checked_links = check_files(root, [source])

        self.assertEqual(checked_links, 2)
        self.assertEqual(
            [problem.reason for problem in problems],
            [
                "relative link target does not exist",
                "relative link escapes repository",
            ],
        )

    def test_accepts_encoded_relative_directory_and_root_paths(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            docs = root / "docs"
            product = docs / "product docs"
            product.mkdir(parents=True)
            (product / "PRD.md").write_text("# PRD\n", encoding="utf-8")
            (root / "README.md").write_text("# Readme\n", encoding="utf-8")
            source = docs / "guide.md"
            source.write_text(
                "[product](product%20docs/PRD.md?view=full#scope)\n"
                "[root](/README.md)\n",
                encoding="utf-8",
            )

            problems, checked_links = check_files(root, [source])

        self.assertEqual(checked_links, 2)
        self.assertEqual(problems, [])


if __name__ == "__main__":
    unittest.main()
