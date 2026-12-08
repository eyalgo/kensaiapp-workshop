# Self-answer report — ka-desk software design document

This report records one stand-in round on the software design document's open-issues companion. It confirmed the companion's one item, with one addition, in the CTO's seat. Nothing was left for the owner, and no companion was opened elsewhere.

## Header

- **Companion:** `products/ka-desk/docs/SDD_open_issues.md`
- **Document:** `products/ka-desk/docs/SDD.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-08
- **Sources re-read:** The journey server's own source in the shared core, `<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, read 2026-12-08. It says what the item says it says. A call that names `instance_root` is refused only when the value is not a string or not an absolute path (L1626-L1638). The test of whether a folder is an instance, a folder holding `AGENTS.md` and `system/projects/`, is applied only to the server's own working directory, for a call that leaves `instance_root` out (L84-L91). `read_journey` refuses a project with no journey folder under the named root with one message, "No journey folder for project '<project>' under '<instance_root>'", whichever of the two is wrong (L520-L524, L1278-L1288). It also found what the item did not say: `read_change_step` and `read_walk_states` each state that the tool "does not need the project's folder to exist", and neither refuses a name with no folder (L415-L421, L469-L473, L1311-L1316, L1339-L1347).
- **Inputs read:** SDD Draft (7), whole · SDD companion no Status line · SRS Settled (6), FR-9 to FR-12, FR-54, DR-1 to DR-3, AC-18, AC-19, AC-30, RN-1 · UXD Settled (7), § 4, UX-F5, UX-F6, UX-S1, UX-S9, UX-S10, UX-I15, UX-A9, RN-30 · `products/ka-desk/docs/trail/sdd/cycle-5.md` and `self_answer-8.md`, read for the prior round · the project card · Writing bar Settled (1.2.1).
- **Liveness:** Checked 2026-12-08: the companion's header names `SDD.md`, a bare filename, and that file sits beside it in `products/ka-desk/docs/`.
- **Report home:** The document's trail, per `<CORE>/doctrine/setup/kensaiapp_structure.md` § A trail is not the document's sibling. The directory held reports numbered 1 to 8 on 2026-12-08, so this run takes 9.
- **Scope:** No item list was supplied, so every open item was eligible. The companion holds one item, 2.2, and §§ 1, 3, 4 and 5 each read "None".

## Items worked

### 2.2 — Say that the first reading cannot tell a wrong project name from a folder that is not an instance

- **Bucket:** 2. Choices to confirm — a best-effort answer was drafted; confirm or override
- **Verdict:** confirmed with addition
- **Why:** Confirm the correction, and add which reading it is about. The item carries `Seat: cto`, and this run sits in that seat. The change lands in the SDD alone: `look-and-read`'s *Rests on*, the command-and-result half of its *Reached when*, § 11's row and the first Open Question, every one a CTO lane in the SDD's own table (`products/ka-desk/docs/SDD.md:L36-L56`). It commits nobody to anything outside the document, and no ground is out of sight: the one fact it turns on is the server's source, which this run read. So the call is this seat's, not the owner's.
  The draft holds for the reason it gives. Version 6 said that whether a folder serves as an instance is taken from the server's answer to its first reading. The source says otherwise, as the Sources line records: a named `instance_root` is checked only for being an absolute path, the instance-root test is applied only to the server's own working directory, and `read_journey` refuses a wrong name and a folder that is not an instance with the same words. A sentence that said the server judged the folder would have a delivery Architect mark the instance "Missing" on a typo, which SRS FR-10's missing state does not mean. So version 7's draft is right to say that today's server does not judge the folder, that the refusal is shown in the server's words, and that the instance is not marked missing on it.
  The draft is incomplete on one case, and the addition is that case. The SDD says "a reading", "the first reading" and "the three readings" without saying which reading's refusal is the one shown and which reading's answer opens the project view (`products/ka-desk/docs/SDD.md:L324-L325,L512`). That matters, because the three readings do not agree on a wrong name. `read_journey` refuses it. `read_change_step` and `read_walk_states` both answer for a name that has no folder, each saying so in its own description, with no walk and no step. A design that opened the project view on any reading's answer would open a typo as a project whose state cannot be shown yet, which is the wrong-name case wearing the resting case's clothes, and the refusal under the instance would never be seen. So the addition names `read_journey` as the reading whose answer opens the project view and whose refusal is shown, and says that an answer from either of the other two alone never opens a project and is not shown as the named project's state while `read_journey` is refused. This is the technical half of the rule, and it is the CTO's: the UXD's settled entry says "the server reads the project" and "the server refuses the reading" without naming a tool (`products/ka-desk/docs/UXD.md:L264-L267,L284-L291`), and nothing in it moves. The same addition covers the refusal the server gives when a journey file cannot be read (`server.py:L525-L528`): shown in the server's words, read as neither a wrong name nor a non-instance.
  Check 3 found no contradiction. SRS FR-9 still holds: ka-desk judges nothing from the folder's files, and it now also stops claiming the server did (`products/ka-desk/docs/SRS.md:L99`). FR-10's "or is not an instance" clause needs the server's word, which the server does not give; FR-54 says a part that needs what the server does not give is not offered, and the settled UXD already draws that line: "only a folder that is gone is marked" (`products/ka-desk/docs/SRS.md:L100,L165`; `products/ka-desk/docs/UXD.md:L298-L300`). The SRS is not reopened: no statement in it is false, and the gate it already states covers the case. The UXD agrees with the correction, because the same seat that raised this item wrote it there on the UXD's round (UX-F5, UX-F6 step 8, UX-S9, RN-30), and the SDD's version 7 follows UXD version 7 for the field. The prior round's answer on this companion, 2.1, said the first reading's answer was "the server's word on the folder"; RN-16 records that the UXD's round corrected that clause and this item is its technical half, so this answer and that one are not in conflict (`products/ka-desk/docs/SDD.md:L540,L542`).
  Check 4: the empty case, an empty field, sends no reading, which the UXD settles. The absent case, a server that cannot be reached, is a different state from a refusal and is already in `look-and-read`'s bar and UX-F5. The stale case, a server that one day judges the folder, is named: the *Rests on* dates its claim to 2026-12-08, the first Open Question checks instance validation before `switch-and-continue`, and UX-F6 step 7's order returns when the server can say so. The concurrent case, a second name while a reading is in flight, is the generation tagging § 3 already requires (`products/ka-desk/docs/SDD.md:L160`). The refused case is the item. A plain "confirmed" was close; what tipped it was the two readings that answer for a name with no folder, which the item's own rationale cites and the draft does not follow through.

## Left for the owner

None this run.

## Skipped

None this run. The companion's one item carried an unfilled slot addressed to the CTO, and no item was addressed to another actor.

## Companions opened

None this run. The SDD was read whole and no change was found that the item did not raise: the server citations in RN-18 and `look-and-read`'s *Rests on* point at the lines they describe, and the UXD and SRS agree with the correction.

## Launchers owed

- **products/ka-desk/docs/SDD.md** — `<CORE>/launchers/skill/launcher.sh product-sdd ka-desk`
