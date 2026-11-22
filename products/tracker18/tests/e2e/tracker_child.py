"""The program the end-to-end run starts its own tracker with.

Serves SRS NFR-11 and acceptance criterion AC-2. NFDR QC-86 has the run's tracker listen on the
loopback only, and on a port the tracker itself picks, never the operator's: the address handed to
the product's own start is the loopback with port 0, and the saved-data location is the one the
run gives, inside its own temporary folder. This is a module run with `python -m`, never a source
string, so the architecture walk can read the call it makes.
"""

from __future__ import annotations

import sys
from collections.abc import Sequence
from pathlib import Path

import main as tracker


def main(argv: Sequence[str]) -> int:
    """Start the tracker on the loopback, on a free port, at the location given first."""
    return tracker.start(("127.0.0.1", 0), Path(argv[0]))


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
