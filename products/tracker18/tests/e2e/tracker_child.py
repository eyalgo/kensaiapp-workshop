"""The program the end-to-end run starts its own tracker with.

Serves SRS NFR-11 and acceptance criterion AC-2. NFDR QC-86 has the run's tracker listen on the
loopback only, and never on the operator's port: the address handed to the product's own start is
the loopback with port 0, so the tracker picks a free port itself, unless the run gives a port,
and then it is that one. The saved-data location is the one the run gives, inside its own
temporary folder. This is a module run with `python -m`, never a source
string, so the architecture walk can read the call it makes.
"""

from __future__ import annotations

import sys
from collections.abc import Sequence
from pathlib import Path

import main as tracker


def main(argv: Sequence[str]) -> int:
    """Start the tracker on the loopback at the location given first, on the port given second.

    With no port given the port is 0, and the tracker picks a free one.
    """
    port = int(argv[1]) if len(argv) > 1 else 0
    return tracker.start(("127.0.0.1", port), Path(argv[0]))


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
