# Self-answer report — ka-desk UX Design Specification

This report records one stand-in round on the UXD's open-issues companion. It confirmed the companion's one item, the field where the owner names the project, with additions and one correction. It raised one change on the UXD, as a new item left for the next round, and one on the SDD.

## Header

- **Companion:** `products/ka-desk/docs/UXD_open_issues.md`
- **Document:** `products/ka-desk/docs/UXD.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-08
- **Sources re-read:** The journey server's source in the shared core, `<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, read 2026-12-08. It defines `read_journey`, `read_change_step`, `read_walk_states`, the move tools and the launcher tools, and no tool lists an instance's projects or judges whether a folder is an instance. A call that names `instance_root` is checked only for being an absolute path. The instance-root test, a folder holding `AGENTS.md` and `system/projects/`, applies only when the call leaves `instance_root` out (L84-L91, L1621-L1638). `read_journey` on a folder with no `system/projects/<project>/journey/` is refused with "No journey folder for project '<project>' under '<instance_root>'. … Check the name against the folders in system/projects/." (L520-L524), whether the folder or the name is wrong. `read_walk_states` "does not need the project's folder to exist" (L470-L473).
- **Inputs read:** UXD Settled (5), whole · the UXD companion, whole · PRD Settled (8), § Core Features *Project switcher* and § Gates & External Dependencies · SRS Settled (6), FR-8 to FR-19, FR-54, DR-2, DR-3, AC-18, AC-19 · SDD Draft (6), § 6 `look-and-read`, § 7, TO-7, RN-6, RN-15, RN-16 and its Open Questions · the SDD companion, whole · the owner's re-cut, `products/ka-desk/docs/trail/sdd/cycle-4.md:L60-L89` · `products/ka-desk/docs/trail/sdd/self_answer-8.md`, the round that raised this item · DESIGN, the field contract (`products/ka-desk/docs/DESIGN.md:L458-L466`) · CONTENT, searched for removal and the project name (`products/ka-desk/docs/CONTENT.md:L113`).
- **Liveness:** Checked 2026-12-08. The companion's header names `UXD.md`, a bare filename, and that file sits beside it (`products/ka-desk/docs/UXD_open_issues.md:L3`).
- **Report home:** The document's trail, per `<CORE>/doctrine/setup/kensaiapp_structure.md` § A trail is not the document's sibling. The directory held reports numbered 1 to 6 on 2026-12-08, so this run takes 7.
- **Scope:** No item list was supplied, so every open item was eligible. The companion held one item, 2.1, and §§ 1 and 3 read "None".

## Items worked

### 2.1 — Let the owner name the project in a labelled field while the journey server cannot list an instance's projects

- **Bucket:** 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The field is confirmed. The draft's first-use argument does not fully hold, so its additions include one correction.
  *Seat.* This is the UXD's own question, in the CDO's seat: how the owner reaches a project while the server cannot list projects. The product call behind it is already the owner's. On 2026-12-08 the owner ruled that the owner names the project and that no list is worked out from folders (`products/ka-desk/docs/trail/sdd/cycle-4.md:L76-L82`). Nothing here binds a person, money or a risk the owner carries, so it is not left for the owner.
  *What holds.* The settled UXD has no way in for this case. UX-F5's failure path and UX-S9's error column only say the projects cannot be listed yet (`products/ka-desk/docs/UXD.md:L259-L260,L369`). The field keeps SRS FR-54's shape: the gated list is not offered and the rest works (`products/ka-desk/docs/SRS.md:L165`). The typed project is the last-open project DR-2 already keeps, so the one setting holds nothing new (`products/ka-desk/docs/SRS.md:L250-L251`). The empty-field, unreachable-server, focus and give-way rules follow the UXD's own patterns: UX-S3a, UX-I4, UX-I9, UX-I10 and UX-I14. The field reuses DESIGN's field contract as a one-line field, like the find field (`products/ka-desk/docs/DESIGN.md:L458-L466`). The server's tool list confirms that no tool lists projects.
  *What does not hold, and the correction.* The draft says the server's answer to the first reading "is its word on the folder", and that a folder the server says is not an instance is marked missing. The SDD says the same: "Whether a folder serves as an instance is taken from the server's answer to its first reading" (`products/ka-desk/docs/SDD.md:L325`). Re-read at the source, the server never says that (see *Sources re-read*). A folder that is not an instance and a wrong project name in a real instance get the same refusal. If ka-desk marked the folder "Missing" on that refusal, it would show "Missing" for a typo. SRS FR-9 forbids ka-desk judging the folder from its files, so ka-desk cannot close the gap itself either. So the refusal is shown under the instance in the server's words, with the typed name kept. The instance is not marked missing on it. The refusal is not read as UX-S1's "<project> has no journey yet", because ka-desk cannot tell that case from a wrong name.
  *Failure paths.* Refused: without a missing mark, a wrong folder chosen at first use would stay on the list with no way off it. The UXD offers "Remove from the list" only on a missing instance. So the answer offers it on an instance added this way (UX-I15; SRS FR-10), and the general case is raised as § 2.2 below. Stale: UX-F6 step 7's order, the server's word on the folder before the project list, comes back once the server can judge an instance, just as the field gives way once it can list projects. Concurrent: a second name sent while a reading is in flight replaces the first, and an answer to the earlier name never opens over it. The SDD's generation tags carry that (`products/ka-desk/docs/SDD.md:L160`). Empty: the field opens empty, with no name pre-filled. The project open now is already named under its instance (UX-S9), and a pre-filled field would make Enter reopen it. Absent: the opening control is withdrawn with the reason and the text is kept, as the draft says.
  *Settled record.* No contradiction with the PRD: its *Project switcher* is still gated, and its contingency holds (`products/ka-desk/docs/PRD.md:L288-L294,L552-L577`). The SDD's *Rests on* sentence contradicts the server source, so that change is raised on the SDD's companion as § 2.2, committed before this slot was written (see Companions opened).
  *Close call.* A plain "confirmed" was close, because the draft's form is right. What decided it was the first-use refusal. The draft's own premise, that the first reading tells ka-desk whether the folder is an instance, is false at the source today. `look-and-read`'s first-use bar rests on it, and `install-and-use` repeats that bar from the app icon.
  *Follow-on, not raised.* `DESIGN.md`'s field contract and `CONTENT.md` do not name a project-name field. Neither is raised now, because the UXD has not folded the field yet and the owner may still override it. Once `product-uxd` folds it, both are upstream-moved consequences for their own seats.

## Left for the owner

None this run.

## Skipped

None this run. The companion's one item carried an unfilled slot addressed to the CDO, and no item was addressed to another actor (`products/ka-desk/docs/UXD_open_issues.md` § 2, as it stood when this run began, read 2026-12-08).

## Raised on this document

### 2.2 — Offer "Remove from the list" on every listed instance, as SRS FR-10 requires

- **What the document is owed:** "Remove from the list" on every instance on the project list, not only a missing one, in UX-F5 and UX-S9.
- **Why it is worth a cycle:** It contradicts a document it must agree with (`<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` § The items are not the whole of what a document is owed). SRS FR-10: "The owner must be able to remove any instance" (`products/ka-desk/docs/SRS.md:L100`). The UXD offers removal only on a missing instance (`products/ka-desk/docs/UXD.md:L254-L255,L369`). § 2.1's answer makes it matter now: a wrong folder chosen at first use is no longer marked missing, so without this it can never be removed.

## Companions opened

- **products/ka-desk/docs/SDD_open_issues.md** — **appended** — companion to `SDD.md`, item 2.2, landed in commit `07f985c9214773cc77f6951019cff8452602164a`

The appended item, in choices to confirm and seated `cto`, proposes that the SDD's `look-and-read` stop saying that a folder's standing is taken from the first reading, because the server's refusal cannot tell a wrong name from a folder that is not an instance. It carries a provenance blockquote, and its slot is at its placeholder. `git show --stat 07f985c9` reports that file alone, 41 insertions. The slot of § 2.1 here names it, with that commit, as the skill requires.

## Launchers owed

- **products/ka-desk/docs/UXD.md** — `<CORE>/launchers/skill/launcher.sh product-uxd ka-desk`
- **products/ka-desk/docs/SDD.md** — `<CORE>/launchers/companion-self-answer/launcher.sh ka-desk SDD`
