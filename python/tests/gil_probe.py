#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, in a fresh process."""

import importlib
import json
import sys


def gil_enabled() -> bool:
    """Return the GIL flag; a Python without the function has a lock."""
    return getattr(sys, "_is_gil_enabled", lambda: True)()


def main() -> None:
    """Print a JSON list: the GIL flag before the import and after it."""
    before = gil_enabled()
    importlib.import_module("pyrmathfluidfriction")

    after = gil_enabled()
    sys.stdout.write(json.dumps([before, after]) + "\n")


if __name__ == "__main__":
    main()
