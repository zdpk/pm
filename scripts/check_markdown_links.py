#!/usr/bin/env python3
"""Check repository-owned Markdown files for broken relative links."""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path
from urllib.parse import unquote, urlsplit


FENCE_RE = re.compile(r"^[ \t]{0,3}(`{3,}|~{3,})")
INLINE_CODE_RE = re.compile(r"(`+)(.*?)\1")
INLINE_LINK_RE = re.compile(
    r"!?\[[^\]\n]*\]\(\s*"
    r"(?P<target><[^>\n]+>|(?:\\.|[^)\s])+)"
    r"(?:\s+(?:\"[^\"]*\"|'[^']*'|\([^)]*\)))?\s*\)"
)
REFERENCE_LINK_RE = re.compile(
    r"^[ \t]{0,3}\[[^\]\n]+\]:[ \t]*"
    r"(?P<target><[^>\n]+>|\S+)",
    re.MULTILINE,
)
SCHEME_RE = re.compile(r"^[A-Za-z][A-Za-z0-9+.-]*:")
MARKDOWN_ESCAPE_RE = re.compile(r"\\(.)")


@dataclass(frozen=True)
class Link:
    line: int
    target: str


@dataclass(frozen=True)
class Problem:
    source: Path
    line: int
    target: str
    reason: str

    def display(self, root: Path) -> str:
        try:
            source = self.source.relative_to(root)
        except ValueError:
            source = self.source
        return f"{source}:{self.line}: {self.reason}: {self.target}"


def _without_code(text: str) -> str:
    """Blank fenced and inline code while preserving line positions."""

    output: list[str] = []
    fence_marker: str | None = None
    fence_length = 0

    for line in text.splitlines(keepends=True):
        match = FENCE_RE.match(line)
        if fence_marker is None and match:
            fence_marker = match.group(1)[0]
            fence_length = len(match.group(1))
            output.append("\n" if line.endswith("\n") else "")
            continue

        if fence_marker is not None:
            if match and match.group(1)[0] == fence_marker and len(match.group(1)) >= fence_length:
                fence_marker = None
                fence_length = 0
            output.append("\n" if line.endswith("\n") else "")
            continue

        output.append(INLINE_CODE_RE.sub(lambda found: " " * len(found.group(0)), line))

    return "".join(output)


def extract_links(text: str) -> list[Link]:
    searchable = _without_code(text)
    matches = list(INLINE_LINK_RE.finditer(searchable))
    matches.extend(REFERENCE_LINK_RE.finditer(searchable))
    matches.sort(key=lambda found: found.start())
    return [
        Link(
            line=searchable.count("\n", 0, found.start()) + 1,
            target=found.group("target"),
        )
        for found in matches
    ]


def _relative_path(target: str) -> str | None:
    target = target.strip()
    if target.startswith("<") and target.endswith(">"):
        target = target[1:-1].strip()

    target = MARKDOWN_ESCAPE_RE.sub(r"\1", target)
    if not target or target.startswith("#") or target.startswith("//") or SCHEME_RE.match(target):
        return None

    parsed = urlsplit(target)
    if not parsed.path:
        return None
    return unquote(parsed.path)


def check_files(root: Path, markdown_files: list[Path]) -> tuple[list[Problem], int]:
    root = root.resolve()
    problems: list[Problem] = []
    checked_links = 0

    for source in sorted(markdown_files):
        source = source.resolve()
        try:
            text = source.read_text(encoding="utf-8")
        except (OSError, UnicodeError) as error:
            problems.append(
                Problem(
                    source=source,
                    line=1,
                    target=str(source),
                    reason=f"cannot read Markdown file ({error.__class__.__name__})",
                )
            )
            continue

        for link in extract_links(text):
            relative_path = _relative_path(link.target)
            if relative_path is None:
                continue

            checked_links += 1
            candidate = (
                root / relative_path.lstrip("/")
                if relative_path.startswith("/")
                else source.parent / relative_path
            ).resolve(strict=False)

            try:
                candidate.relative_to(root)
            except ValueError:
                problems.append(
                    Problem(
                        source=source,
                        line=link.line,
                        target=link.target,
                        reason="relative link escapes repository",
                    )
                )
                continue

            if not candidate.exists():
                problems.append(
                    Problem(
                        source=source,
                        line=link.line,
                        target=link.target,
                        reason="relative link target does not exist",
                    )
                )

    return problems, checked_links


def repository_root() -> Path:
    result = subprocess.run(
        ["git", "rev-parse", "--show-toplevel"],
        check=True,
        capture_output=True,
        text=True,
    )
    return Path(result.stdout.strip())


def repository_markdown_files(root: Path) -> list[Path]:
    result = subprocess.run(
        [
            "git",
            "-C",
            str(root),
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
            "--",
            "*.md",
        ],
        check=True,
        capture_output=True,
    )
    return [
        root / Path(raw_path.decode("utf-8"))
        for raw_path in result.stdout.split(b"\0")
        if raw_path
    ]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.parse_args()

    try:
        root = repository_root()
        markdown_files = repository_markdown_files(root)
    except (OSError, subprocess.CalledProcessError, UnicodeError) as error:
        print(f"Markdown link check could not inspect the repository: {error}", file=sys.stderr)
        return 2

    problems, checked_links = check_files(root, markdown_files)
    if problems:
        for problem in problems:
            print(problem.display(root), file=sys.stderr)
        print(
            f"Markdown link check failed: {len(problems)} problem(s) "
            f"across {len(markdown_files)} file(s).",
            file=sys.stderr,
        )
        return 1

    print(
        f"Markdown relative links OK "
        f"({len(markdown_files)} file(s), {checked_links} local target(s))."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
