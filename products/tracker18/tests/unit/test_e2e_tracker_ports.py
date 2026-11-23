"""Unit tests of the registry of the ports of the trackers the run started (layer 1).

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-74 (the harness is replaceable behind its own seams)
and QC-86 (a browser opens the tracker at its own loopback address) are the rules: a port the run
opened stays used once it is closed, so no later tracker takes it, and an address is read as a
loopback tracker's only when it names the loopback host and a port.
"""

from __future__ import annotations

import pytest

from tests.e2e.tracker_ports import LOOPBACK, OPERATORS_PORT, TrackerPorts, split_address

PORT = 41234
OTHER_PORT = 41235


def test_the_operators_port_and_the_loopback_host_are_named_once():
    assert OPERATORS_PORT == 8018
    assert LOOPBACK == "127.0.0.1"


def test_an_opened_port_is_open_and_used():
    ports = TrackerPorts()
    ports.open(PORT)
    assert ports.is_open(PORT)
    assert ports.was_used(PORT)


def test_a_closed_port_is_not_open_and_is_still_used():
    ports = TrackerPorts()
    ports.open(PORT)
    ports.close(PORT)
    assert not ports.is_open(PORT)
    assert ports.was_used(PORT)


def test_a_port_never_opened_is_neither_open_nor_used():
    ports = TrackerPorts()
    assert not ports.is_open(PORT)
    assert not ports.was_used(PORT)


def test_closing_one_port_leaves_another_open():
    ports = TrackerPorts()
    ports.open(PORT)
    ports.open(OTHER_PORT)
    ports.close(PORT)
    assert ports.is_open(OTHER_PORT)


def test_a_port_opened_again_after_it_closed_is_open_again():
    ports = TrackerPorts()
    ports.open(PORT)
    ports.close(PORT)
    ports.open(PORT)
    assert ports.is_open(PORT)


def test_closing_a_port_never_opened_changes_nothing():
    ports = TrackerPorts()
    ports.close(PORT)
    assert not ports.is_open(PORT)
    assert not ports.was_used(PORT)


@pytest.mark.parametrize(
    ("address", "expected"),
    [
        (f"http://127.0.0.1:{PORT}", (PORT, "")),
        (f"http://127.0.0.1:{PORT}/", (PORT, "/")),
        (f"http://127.0.0.1:{PORT}/x?y", (PORT, "/x?y")),
        (f"http://127.0.0.1:{PORT}?y", (PORT, "?y")),
        ("http://127.0.0.1:65535/projects", (65535, "/projects")),
    ],
)
def test_split_address_reads_the_port_and_the_rest_of_an_address(address, expected):
    assert split_address(address) == expected


@pytest.mark.parametrize(
    "address",
    [
        f"http://localhost:{PORT}/",
        f"http://127.0.0.2:{PORT}/",
        f"http://example.test:{PORT}/",
        f"https://127.0.0.1:{PORT}/",
        "http://127.0.0.1:/",
        "http://127.0.0.1/",
        f"http://127.0.0.1:{PORT}x/",
        f"http://127.0.0.1:{PORT}#top",
        "http://127.0.0.1:65536/",
        "",
    ],
)
def test_split_address_gives_none_for_an_address_that_is_not_a_loopback_tracker(address):
    assert split_address(address) is None
