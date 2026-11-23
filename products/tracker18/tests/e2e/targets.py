"""The description of an element a step looks for, with no lookup and no library's type.

Serves SRS NFR-11 and acceptance criterion AC-2. NFDR QC-74 keeps the harness behind its own
seams, so a target is plain values that both adapters read and neither imports a library for. A
target is a selector, a role and a name, or a label, optionally inside another target. It also
says, in the words the Content Editor fixed, what a step looked for, which is how a failed step
names its element.
"""

from __future__ import annotations

from dataclasses import dataclass
from enum import Enum

SELECTOR_WORDS = "element that the selector '{text}' finds"
ROLE_WORDS = "visible {role} whose name contains '{text}' in any letter case"
LABEL_WORDS = "visible field whose label contains '{text}' in any letter case"
INSIDE_WORDS = "{target} inside any {scope}"
ROLES = ("button", "link")
BUTTON_CANDIDATES = (
    "button",
    "input[type=button]",
    "input[type=submit]",
    "input[type=reset]",
    "input[type=image]",
    "[role=button]",
)
LINK_CANDIDATES = ("a[href]", "area[href]", "[role=link]")
LABEL_CANDIDATES = ("input", "select", "textarea", "[role=textbox]")
ROLE_CANDIDATES = {"button": BUTTON_CANDIDATES, "link": LINK_CANDIDATES}


class TargetKind(Enum):
    """The three ways a step looks for an element."""

    CSS = "css"
    ROLE = "role"
    LABEL = "label"


CSS = TargetKind.CSS
ROLE = TargetKind.ROLE
LABEL = TargetKind.LABEL


@dataclass(frozen=True)
class Target:
    """What a step looks for: its kind, its selector, name or label, and what it is inside.

    `text` is the selector for a CSS target, the name for a role target and the label for a label
    target. `role` is set for a role target only.
    """

    kind: TargetKind
    text: str
    role: str | None = None
    scope: Target | None = None

    def within(self, scope: Target) -> Target:
        """The same target, looked for inside each match of the scope."""
        return Target(self.kind, self.text, self.role, scope)

    @property
    def candidates(self) -> tuple[str, ...]:
        """The selectors of the elements that can be the target, before a browser narrows them."""
        if self.kind is CSS:
            return (self.text,)
        if self.kind is LABEL:
            return LABEL_CANDIDATES
        return ROLE_CANDIDATES[str(self.role)]

    def describe(self) -> str:
        """The target in the words a failure message gives, its scope read outward."""
        own = self._own_words()
        if self.scope is None:
            return own
        return INSIDE_WORDS.format(target=own, scope=self.scope.describe())

    def _own_words(self) -> str:
        if self.kind is CSS:
            return SELECTOR_WORDS.format(text=self.text)
        if self.kind is LABEL:
            return LABEL_WORDS.format(text=self.text)
        return ROLE_WORDS.format(role=self.role, text=self.text)


def css(selector: str) -> Target:
    """A target found by a selector."""
    return Target(CSS, selector)


def role(role: str, name: str) -> Target:
    """A target found by its role and name; only a button and a link are looked up."""
    if role not in ROLES:
        raise ValueError(f"A step looks up a button or a link by its name, not a {role!r}.")
    return Target(ROLE, name, role)


def label(text: str) -> Target:
    """A target found by its label."""
    return Target(LABEL, text)
