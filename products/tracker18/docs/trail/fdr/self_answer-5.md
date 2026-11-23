# Self-answer report — fdr.md

## Header

- **Companion:** `products/tracker18/docs/fdr_open_issues.md`
- **Document:** `products/tracker18/docs/fdr.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.4.0
- **Date:** 2026-11-23
- **Sources re-read:** None. Nothing this run decided rests on a source outside this repository. The
  raised item rests only on records here, each read at its own file: `fdr.md`, the SDD at version 8
  (§ 4 RT-4 and its Open Questions) and the SRS at version 5 (§ 5.3).

## Items worked

None this run.

## Left for the owner

None this run.

## Skipped

- **3.1 — The instructions and the end-to-end rules still name the released Safari and `safaridriver --enable`** —
  its **Answer** slot was already filled when this run began, with the owner's own ruling of
  2026-11-23, "Use WebKit.", as the PM recorded it. A filled slot is an answer already given, so the
  item was left exactly as it stands. One already-filled slot was skipped in all. The item says its
  fold waits until the SRS and the SDD have folded their own items on the same ruling. Both have:
  the SRS settled at version 5 and the SDD at version 8, each with headless WebKit in place of the
  released Safari. So the fold is now due. What the item says is still unsettled by the ruling, where
  the WebKit leg runs and what its release line names, is now settled upstream. SDD § 4 RT-4 at
  version 8 runs the leg on every machine the suite runs on, from the WebKit build the pinned
  Playwright release bundles. SRS NFR-11 at version 5 asks for no particular WebKit release. The fold
  follows those rather than drafting them.

## Raised on this document

### 2.1 — Three more FDR passages the WebKit ruling made false, which item 3.1 does not list

- **What the document is owed:** R-11 should say that setup also fetches the WebKit build. A rule
  should give the Linux step for the WebKit build's system libraries, which asks for administrator
  rights. RN-3 and RN-14 should point at the Review Note that records the WebKit fold, because each
  states the SDD's Safari set-up as current.
- **Why it is worth a cycle:** two grounds from the prompt's § *The items are not the whole of what
  a document is owed*: a fact in the document is now false, and something upstream moved that the
  document has not seen. The measurements, each read on disk:
  - `fdr.md` R-11 says "Setup fetches the test dependencies and builds the Chrome and Firefox
    images", and says nothing else. SDD § 4 RT-4 at version 8 adds a one-time
    `uv run playwright install webkit` step, run with the network on, and SRS § 5.3 at version 5 has
    the WebKit build fetched once so the network-off run finds it.
  - SDD § 4 RT-4 at version 8 has the Linux instructions give
    `uv run playwright install --with-deps webkit`, which runs the distribution's package manager and
    asks for administrator rights. No FDR rule says so. The withdrawn R-201 recorded that no browser
    installs through the package manager.
  - RN-3 says that tracker18's tests drive "Safari on a Mac" (SDD § 4 RT-4). RN-14 says that
    Selenium drives the released browsers and lists "Safari's driver" among the SDD's Open
    Questions. The SDD at version 8 drives headless WebKit through Playwright, and its Open
    Questions ask about the WebKit build instead.

  Item 3.1's *Where it shows* list names none of these, and its slot is filled, so it cannot be
  revised. A fold that worked only from that list would leave the three standing. The item sits in
  *Choices to confirm* with its slot at the placeholder: the reasoning is this run's, and the
  decision is the next round's. The same `product-fdr` run that folds item 3.1 can draft this item
  into the FDR. This was close to not raising. A `product-fdr` run reads the SDD whole and might
  reach R-11 without being told. What tipped it is that the administrator-rights step is a new
  instruction, not a rewording, and no line in the FDR leads a fold to it.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/fdr.md** — `<CORE>/launchers/skill/launcher.sh product-fdr tracker18`
