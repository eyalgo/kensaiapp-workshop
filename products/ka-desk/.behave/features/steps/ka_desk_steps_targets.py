"""Rendered target-size assertion shared by ka-desk's accessibility steps."""

from __future__ import annotations

from playwright.sync_api import Page

__version__ = "1.0.0"


def targets_at_least_44(on: Page) -> None:
    small = []
    # Fractional animation translations can round a 44px rectangle down by about 0.000015px.
    for control in on.get_by_role("button").or_(on.get_by_role("link")).all():
        if not control.is_visible():
            continue
        box = control.bounding_box()
        if box is None or min(box["width"], box["height"]) < 44 - 0.001:
            small.append((control.inner_text(), box))
    assert not small, f"These targets are smaller than 44 by 44 CSS pixels: {small}"
