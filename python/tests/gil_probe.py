# Copyright (c) 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, in a fresh process."""

import json
import sys


def main() -> None:
    """Print a JSON list: the GIL flag before the import and after it."""
    before = sys._is_gil_enabled()
    import pyrmathfluidfriction  # noqa: F401

    after = sys._is_gil_enabled()
    print(json.dumps([before, after]))


if __name__ == "__main__":
    main()
