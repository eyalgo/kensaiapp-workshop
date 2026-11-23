# Self-answer report — CONTENT.md

## Header

- **Companion:** `products/tracker18/docs/CONTENT_open_issues.md`
- **Document:** `products/tracker18/docs/CONTENT.md`
- **Decided by:** `companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-11-24
- **Sources re-read:** None. No answer this run gave rests on a source outside this repository. It rests
  on `CONTENT.md` version 4, `nfdr.md` version 27 (QC-82 and RN-36), UXD version 4 (UX-S12, § 6),
  `products/tracker18/docs/architecture_open_issues.md` item 3.1, and the earlier report
  `products/tracker18/docs/trail/architecture/self_answer-35.md`.

## Items worked

### 2.1 — The release line gains a place for the number of times the run launched that browser

- **Bucket:** 2. Choices to confirm
- **Verdict:** confirmed with addition
- **Why:** Confirm the draft: the release line carries the number of launches, 1 included. Four additions
  go into the slot, and the fold takes them. Four checks, in order:
  1. *Whose it is.* Every edit lands in `CONTENT.md`, which is the Content Manager's, and the answer
     binds no person, outside party, money or legal position. The one document that might be owed a
     change is the UXD, and it is not (check 3). So the seat is the owner's seat, answered here, and no
     companion is opened elsewhere.
  2. *Whether the draft holds.* It holds for the reason it gives. The quotations are accurate:
     QC-82 at version 27 says the leg's line prints the number of launches, and its *verified by* is a
     `pytester` test that fails when "a leg's line lacks its number of launches". The release line is the
     only line a passing leg prints, so the count has to be on it, and a second line would break QC-82's
     "one line per leg" and sit outside UX-S12's three forms, hence outside § Scope. A pass that took a
     second launch hides a fault from the reader unless the line says so. The draft's one open point,
     whether *A browser that did not start* needs a new formula, is answered below as addition 2. Its
     other point, that WebKit's bracket stays as it is, is right: the bracket names a build and a
     library, and a count is neither.
  3. *Whether it contradicts what is settled.* It does not. § Voice says every word is a claim the product
     can keep, and the harness knows its own number of launches, so the count is a claim it can keep. The
     limit that a release line never says a release is current is untouched. UX-S12's release-line cell
     says the line names "the release the run drove" and that WebKit's names its build and library. It
     never says nothing else may appear, so the count adds a fact to an existing form and adds no state.
     That is why UXD UX-S12 needs no change, which is addition 4. What would have tipped it the other
     way: a UXD sentence saying the line carries the release and nothing more. It has none. One caution
     carries over. QC-82's count came from a stand-in's answer (`nfdr.md` RN-36), and the sentence that
     says which line is the leg's line when a browser does not start is itself waiting on the
     architecture companion's fold. If either reverses, this answer follows it.
  4. *Whether it holds on the failure paths.* *Empty:* a browser launched once still prints "1", so a
     reader can tell one launch from a line that was never counted, which is the draft's own position.
     *Absent:* a browser that failed before any launch, with no image or no build, made no launch, so it
     prints no count and invents none. A browser whose driver reports no version has no release line at
     all, as the pattern already says. *Stale:* the count belongs to this run and is read when the leg
     starts, so no earlier run's number can appear. *Concurrent:* several browsers each print their own
     count on their own line, as the pattern never merges lines. *Refused:* a browser whose pointer
     press missed on every launch has not started, so it has no release line, and its failure line
     carries the number of launches.
  - *Addition 1, the form.* One complete line in one shape. The count is a named placeholder with a
    plural form handled by the localization system, because § Localization forbids a string built from
    pieces and "launch(es)" is such a piece. It sits outside WebKit's bracket. Both examples gain it.
    Where on the line it sits is the fold's call.
  - *Addition 2, the failure line.* No new formula is needed. When a press missed on every launch, that
    miss and the number of launches are the cause the run established, so the failure line names the
    count inside the cause, under *A browser that did not start* as it stands. This closes the draft's
    open judgment, which the Content Manager "may judge otherwise" on. It agrees with `self_answer-35.md`
    § 3.1 on this point.
  - *Addition 3, the words.* The count says how many launches and nothing about why. "Retried", "again",
    "flaky" and "unreliable" are not used. The run knows how many times it launched, and it does not
    know what each launch did.
  - *Addition 4, what the fold touches.* UXD UX-S12 is not changed. In `CONTENT.md` the fold changes the
    pattern's formula and both examples, the sentence in § Scope that names the release line, the
    UX-S12 note in Traceability, the Inputs read line and the version, and adds one review note that
    cites this report and the architecture companion's item 3.1. Nothing else in the pattern moves.
    The Developer places the strings from the Content Editor's `change_text.md`, so no string is
    written here.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/CONTENT.md** — `<CORE>/launchers/skill/launcher.sh product-content tracker18`
