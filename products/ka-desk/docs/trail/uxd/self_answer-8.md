# Self-answer report — ka-desk UX Design Specification

This report records one stand-in round on the UXD's open-issues companion. It confirmed the
companion's one item, removal of any instance from the project list, with additions for the
confirmation, focus and what removal leaves running. It opened one companion, on the design
language, for the "Project name" field that UXD version 6 added.

## Header

- **Companion:** `products/ka-desk/docs/UXD_open_issues.md`
- **Document:** `products/ka-desk/docs/UXD.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-08
- **Sources re-read:** None. Every answer this run gave rests on documents in this repository; none
  rests on a vendor's documentation or another outside source.
- **Inputs read:** UXD Draft (6), whole · the UXD companion, whole · PRD Settled (8), § Core
  Features *Project switcher* and § UX Notes *An instance or project is gone*
  (`products/ka-desk/docs/PRD.md:L288-L294, L414-L415`) · SRS Settled (6), FR-9, FR-10, NFR-10, DR-1
  to DR-3, AC-19 · FDR Settled (14), R-11 and R-12 (`products/ka-desk/docs/fdr.md:L78-L79`) · SDD
  Draft (6), searched for removal, with TO-7 and the switcher's reached-when · CONTENT Settled (2),
  its removal terminology and the leaving-or-removing pattern (`products/ka-desk/docs/CONTENT.md:L65,
  L113, L211`) · DESIGN Settled (5), its inputs line and § Components *Field* · the previous round's
  report, `products/ka-desk/docs/trail/uxd/self_answer-7.md`.
- **Liveness:** Checked 2026-12-08. The companion's header names `UXD.md`, a bare filename, and that
  file sits beside it (`products/ka-desk/docs/UXD_open_issues.md:L3`).
- **Report home:** The document's trail. The directory held reports numbered 1 to 7 on 2026-12-08,
  so this run takes 8.
- **Scope:** No item list was supplied, so every open item was eligible. The companion held one
  open item, 2.2. §§ 1 and 3 read "None".

## Items worked

### 2.2 — Offer "Remove from the list" on every listed instance, as SRS FR-10 requires

- **Bucket:** 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** Removal is offered on every listed instance, as drafted. The draft holds, and it is
  stronger than it says. Its additions cover a stray key, a run going on in the instance, and
  where focus lands.
  *Seat.* This is the UXD's own question, in the CDO's seat. The edit lands in UX-F5, UX-S9 and
  UX-I15. It binds no person, money or risk the owner carries: removal changes only ka-desk's own
  setting and touches no folder (SRS NFR-10), and a removed instance can be added again. So it is
  not left for the owner.
  *What holds.* The draft's citations check out against the documents: SRS FR-10 asks that "the owner
  must be able to remove any instance" (`products/ka-desk/docs/SRS.md:L100`). The UXD offers removal
  only on a missing instance and on one whose server cannot judge a folder
  (`products/ka-desk/docs/UXD.md:L275-L279, L416, L445`). The draft missed one source that settles it further: FDR R-12
  says the same, "The owner must be able to remove any instance from the list"
  (`products/ka-desk/docs/fdr.md:L79`). So the FDR and the SRS agree and the UXD alone falls short.
  The PRD's "until the owner removes it" (`products/ka-desk/docs/PRD.md:L292`) puts the list in the
  owner's hands and forbids no removal. The override path would move both the SRS and the FDR, and
  would leave an owner with a retired or test instance no way off the list short of deleting its
  folder. CONTENT already words removal ("remove from the list", and that the folder is not touched,
  `products/ka-desk/docs/CONTENT.md:L113, L211`), so no new wording standard is needed.
  *Failure paths, and the additions.*
  Absent: removal touches only ka-desk's setting, so it stays offered while the journey server
  cannot be reached, unlike every move (UX-I9). Without this, an instance whose server is down could
  not be removed, which FR-10's "any" rules out.
  Refused: up to now removal was offered only on an instance that was missing or unjudged. Now it sits
  on every healthy instance, including the one whose project is open. So its confirmation takes
  UX-I4's rule: focus rests on the choice that keeps the instance, and Escape chooses it. A stray
  Enter then never takes a working instance off.
  Concurrent: removal does not stop a walk or a launcher already running in that instance, because
  ka-desk writes nothing in a journey. CONTENT's leaving-or-removing pattern says to "name what is
  lost and what remains" (`products/ka-desk/docs/CONTENT.md:L65`). So the confirmation says the run keeps going and that ka-desk
  stops showing it. An answer or a drop's reason not yet sent in that instance's projects is lost
  with the entry, and the confirmation says so, as quitting does (UX-I6). A named project's reading
  still in flight for a removed instance never opens over the screen, by the same rule UX-F5 step 3
  gives a replaced name.
  Empty: removing the last instance makes the first-use screen the body, by § 4's order.
  Focus: the removed row held focus, and UX-I11 and UX-I22 send focus, when its control leaves, to
  what takes its place. So focus goes to the next instance on the list, else the one before, else
  "Add an instance…". When the body changes by § 4's order, focus goes to that screen's first
  control. The removal is announced (UX-A9), since nothing on screen is left to say it.
  *Settled record.* UX-I15's sentence that removing the open project's instance closes the project
  already exists and is unchanged. UX-F6 step 8 and RN-30's last two sentences, which tie removal to
  a server that cannot judge a folder and say the general case is still open, become the general
  rule on the fold. AC-19 tests a gone instance's removal and is untouched.
  *Close call.* A plain "confirmed" was close, because the draft's change is right as stated. What
  decided it was the stray-key case. A removal now offered on the instance whose project is open
  needs the keep-first focus that UX-I4 gives a stop. UX-I15 states no focus for its confirmation.

## Left for the owner

None this run.

## Skipped

None this run. The companion's one open item carried an unfilled slot addressed to the CDO, and no
item was addressed to another actor (`products/ka-desk/docs/UXD_open_issues.md` § 2, as it stood when
this run began, read 2026-12-08).

## Companions opened

- **products/ka-desk/docs/DESIGN_open_issues.md** — **opened** — companion to `DESIGN.md`, landed in commit `daf291a82345981323ad4d3d223e79ad5b54b6da`

The opened item, 2.1 in choices to confirm, asks `product-design` to give the "Project name" field
on the project list the design language's field contract, as a one-line field like the find field.
It meets the prompt's ground *Something upstream moved and it has not seen it*. UXD version 6 added
the field (UX-F5, UX-S9, RN-30). DESIGN's *Field* paragraph names only the answer, drop-reason and
find fields (`products/ka-desk/docs/DESIGN.md:L458`), and its inputs line reads UXD version 5
(`products/ka-desk/docs/DESIGN.md:L246`). The SDD's first slice opens a project through that field
(SDD TO-7), so a build would have no rule for it. The previous round deferred this until
`product-uxd` had folded the field (`products/ka-desk/docs/trail/uxd/self_answer-7.md`, *Follow-on,
not raised*). UXD version 6 has now folded it. The file carries a provenance blockquote, and its slot is at its
placeholder. `git show --stat daf291a8` reports that file alone, 62 insertions. No item here points
at it, so no slot was waiting on that commit.

Considered and not raised: a design rule for "Remove from the list" on every instance row. That
change rests on this round's answer, which `product-uxd` has not folded yet. It is the design
language's to pick up once the UXD carries it. CONTENT is not owed a change: its generic rules
already cover the field's label and the removal wording.

## Launchers owed

- **products/ka-desk/docs/UXD.md** — `<CORE>/launchers/skill/launcher.sh product-uxd ka-desk`
- **products/ka-desk/docs/DESIGN.md** — `<CORE>/launchers/companion-self-answer/launcher.sh ka-desk DESIGN`
