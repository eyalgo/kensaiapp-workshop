"""Integration test of the port probe the end-to-end run picks a tracker's port with (layer 2).

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-86 (a browser opens the tracker at its own loopback
address) is the rule: the run asks the machine for a free loopback port and never takes the
operator's usual one by name. The test uses a real loopback socket, which is what the probe's
subject is.
"""

from __future__ import annotations

import socket

from tests.e2e.tracker_ports import LOOPBACK, loopback_port


def test_loopback_port_returns_a_port_a_test_can_bind():
    port = loopback_port()
    assert port != 0
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as probe:
        probe.bind((LOOPBACK, port))
