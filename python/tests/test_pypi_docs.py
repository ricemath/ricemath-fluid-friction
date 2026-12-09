# Copyright (c) 2026 Kevin J. Rice
"""Check the documents that the PyPI page links: files, links, text rules and code."""

import re
import subprocess
import sys
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
BASE = "https://github.com/ricemath/ricemath-fluid-friction/blob/main/"
DOCS = {
    "Install": "docs/python-install.md",
    "Wheels": "docs/python-wheels.md",
    "Python notes": "docs/python-notes.md",
}
RUNNABLE = ("docs/python-install.md", "docs/python-notes.md")


def require(condition: object) -> None:
    """Fail a regression check with an observable assertion failure."""
    if not condition:
        pytest.fail("PyPI document contract failed")


def read(name: str) -> str:
    """Read a repository file as text."""
    return (ROOT / name).read_text(encoding="utf-8")


def python_blocks(name: str) -> list[str]:
    """Return the Python blocks of a document that must run."""
    blocks = re.findall(r"(?ms)^```python\n(.*?)^```$", read(name))
    return [block for block in blocks if block.split("\n", 1)[0] != "# not run"]


@pytest.mark.parametrize("name", DOCS.values())
def test_document_has_title_links_and_clean_text(name: str) -> None:
    """Given a document, when read, then its title, links and text are correct."""
    text = read(name)
    require(text.startswith("# "))
    for link in re.findall(r"\]\(([^)]*)\)", text):
        if not link.startswith(("https://", "#")):
            require((ROOT / name).parent.joinpath(link.split("#")[0]).is_file())
    for banned in ("factory-progress", "dev-0", "owner", "path/to/"):
        require(banned not in text.lower())


def test_project_urls_and_readme_links() -> None:
    """Given the metadata and readme, when read, then they link the documents."""
    urls = tomllib.loads(read("python/pyproject.toml"))["project"]["urls"]
    readme = read("python/README.md")
    for key, name in DOCS.items():
        require(urls[key] == BASE + name)
        require(f"]({BASE + name})" in readme)
    require(urls["Changelog"] == BASE + "CHANGELOG.md")
    require((ROOT / "CHANGELOG.md").is_file())


@pytest.mark.parametrize("name", RUNNABLE)
def test_python_blocks_run(name: str) -> None:
    """Given each Python block, when run alone, then it has no error."""
    blocks = python_blocks(name)
    require(blocks)
    for block in blocks:
        result = subprocess.run(
            [sys.executable, "-c", block],
            capture_output=True,
            text=True,
            check=False,
            timeout=20,
        )
        if result.returncode != 0:
            pytest.fail(f"{name}:\n{block}\n{result.stderr}")
