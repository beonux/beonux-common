# SPDX-License-Identifier: MIT OR Apache-2.0
"""The code in the manual is code that runs."""

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


class TestManual(unittest.TestCase):
    """docs/USER-MANUAL.md and the crates."""

    def test_the_code_of_the_manual_is_that_of_the_crates(self) -> None:
        """`cargo test` runs the code in the first comment of each crate, so the manual shows the same."""
        manual = re.findall(r"^```rust.*?^```$", (ROOT / "docs/USER-MANUAL.md").read_text(encoding="utf-8"), re.M | re.S)
        crates = [(ROOT / name / "src/lib.rs").read_text(encoding="utf-8") for name in ("core", "texts", "look")]
        shown = "\n".join(re.sub(r"^//! ?", "", crate, flags=re.M) for crate in crates)
        self.assertEqual(len(manual), 3)
        for code in manual:
            self.assertIn(code, shown)


if __name__ == "__main__":
    unittest.main()
