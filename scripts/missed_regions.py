# SPDX-License-Identifier: MIT OR Apache-2.0
"""Which regions no test reaches, from what `llvm-cov export` says. It fails if there are any.

The same function is in several test programs, and once for each type that it works with. The
report of llvm-cov takes the best one of these copies. Here a region is reached if one copy was.
"""

import json
import sys
from collections import Counter
from pathlib import Path

CODE = 0


def missed(told: dict) -> list[tuple[str, int, int, int, int]]:
    """The file and the place of each region that no copy of its function has reached."""
    reached: Counter[tuple[str, int, int, int, int]] = Counter()
    for function in told["data"][0]["functions"]:
        for *place, count, file, _, kind in function["regions"]:
            name = function["filenames"][file]
            if kind == CODE and not any(part in name for part in ("/tests/", "/rustc", "/.cargo/")):
                reached[(name, *place)] += count
    return sorted(place for place, count in reached.items() if count == 0)


def main() -> int:
    """Name each missed region with its line."""
    places = missed(json.load(sys.stdin))
    for file, line, column, *_ in places:
        text = Path(file).read_text(encoding="utf-8").splitlines()[line - 1]
        print(f"{file}:{line}:{column}: {text.strip()}")
    print(f"coverage: {len(places)} regions are not reached")
    return bool(places)


if __name__ == "__main__":
    sys.exit(main())
