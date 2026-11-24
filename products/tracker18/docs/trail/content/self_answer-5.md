# Self-answer report — CONTENT.md

## Header

- **Companion:** `products/tracker18/docs/CONTENT_open_issues.md`
- **Document:** `products/tracker18/docs/CONTENT.md`
- **Decided by:** `companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-11-24
- **Sources re-read:** None. No answer this run gave rests on a source outside this repository. The
  answers rest on `CONTENT.md` version 5, `nfdr.md` version 28 (QC-82 and § 9's *pointer press*
  bullet), tracker17's `CONTENT.md` at version 22, `tests/e2e/failures.py`, `tests/e2e/releases.py`
  and `tests/e2e/starting.py`, as they stood on 2026-11-24.

## Items worked

### 3.1 — The missed-press cause says the press "missed the page", and the run only knows it missed the button

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write the verbal language
- **Verdict:** answered
- **Why:** Say the smaller true thing: the press missed "the button it was aimed at". The item carries
  no draft, so it is answered from scratch. It cites an occurrence, the product's line, and it corrects
  a false statement and widens nothing. Four checks, in order:
  1. *Whose it is.* The edit lands in `CONTENT.md`, which is the Content Manager's, and binds no person,
     outside party, money or legal position. The seat is the owner's seat, answered here.
  2. *Whether the question holds.* It does. The facts were read at the files. `_press_reaches` in
     `tests/e2e/starting.py` says "whether the button received the press", and `StartPressMissed` prints
     "missed the button it was aimed at". `CONTENT.md` line 325 says "missed the page".
  3. *Whether the answer contradicts what is settled.* It agrees with `nfdr.md` § 9, which records that
     in the measured fault a press sent at (60, 60) "reached the page at about (-1141, 1159), on the
     `html` element". The press reached the page and missed the button, so "missed the page" is false
     of the fault. § Voice says every word is a claim the product can keep. It also agrees with QC-82's
     operative sentence, "when that press misses". One loose sentence in QC-82 reads "does not reach the
     page". That one is `nfdr.md`'s and is raised, below.
  4. *Whether it holds on the failure paths.* *Empty:* a browser that failed before any launch pressed
     nothing, so its line carries no miss. *Absent:* the answer names the button and not where the press
     went, because the run does not know where it landed. *Stale:* the line is built from the run's own
     launches. *Concurrent:* each browser has its own line. *Refused:* not reached.
  - *The example.* Adding the product's line as a third example, with `{launches}` and `{release}` in
    place of the values, lets the answers to 3.2, 3.3 and 3.5 be checked on one real string. Its three
    sentences are 18, 11 and 12 words, and each ends within the carried 20.
  - *What was raised.* QC-82's sentence "A browser whose pointer press does not reach the page has not
    started either" says the same loose thing, and a reader who builds a check from it alone would write
    one that passes in the measured fault. That is a fact in another document, and the run raised it as
    item 2.1 on `architecture_open_issues.md`, which is listed under *Companions opened*. It was close
    to not worth a cycle, because QC-82's next sentences are exact. What tipped it was the reader: a
    check built from the first sentence passes where the constraint wants the leg to fail.

### 3.2 — The formula's step "as the reader types it" has no rule for a step that is a command the run cannot know

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write the verbal language
- **Verdict:** answered
- **Why:** Say the step in words and write no command. The item carries no draft, so it is answered
  from scratch. Four checks, in order:
  1. *Whose it is.* It is a rule about the product's words, so it is the Content Manager's, and it binds
     no one outside this document.
  2. *Whether the question holds.* It does, and it asks only about one form: the restart step. The
     occurrence is the product's line, `StartPressMissed`, which ends "Start the end-to-end run again
     the same way you started this one." The formula's "any command, setting or path" already reads as
     "where there is one", so the gap is only that nothing says what a step is when the run cannot know
     the text. The answer takes the form that occurs and answers any other form "not until it occurs".
  3. *Whether the answer contradicts what is settled.* It agrees with the formula's own last-but-one
     sentence, that a step for a cause nobody established "would be a guess". A command for how the
     reader started the run would be the same guess about the reader's machine. It also agrees with
     tracker17's voice rule that a message states only what the tracker established. One word needs
     care. RN-19 bans "again" in the release line's count, because it would say why a launch was
     repeated. Here "again" names the reader's act of starting the run, in a step, so the two never
     meet and no rule moves.
  4. *Whether it holds on the failure paths.* *Empty:* the run holds no record of how the reader
     started it, which is the case the answer is for. *Absent:* the same. *Stale:* "the same way"
     stays true however the reader started it, from a shell, a script or a service. *Concurrent:* one
     step per line. *Refused:* the step promises no outcome. The measured fault was present in three of
     five runs and absent in two (`nfdr.md` § 9), so a second run may pass, but the line does not say
     it will, because the run knows only what happened on its own launches.
  - *What would have tipped it.* A run that does record the reader's command. It has none, so the
    answer holds.

### 3.3 — No rule says whether WebKit's bracketed release stands inside a failure line

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write the verbal language
- **Verdict:** answered
- **Why:** The bracket stands, and one rule gives it a home: wherever a line in the pattern names a
  browser's release, it spells it as the release line does. The item carries no draft, so it is answered
  from scratch. Four checks, in order:
  1. *Whose it is.* The spelling of a word the product prints is the Content Manager's. The answer binds
     no one outside this document.
  2. *Whether the question holds.* It holds, and it hides a premise. The item asks whether the bracket
     stands "when a failure line gives the same release", and the formula for *A browser that did not
     start* does not say a failure line gives a release at all. The product's line does
     (`StartPressMissed`), so the occurrence is met. The premise is answered together with the bracket,
     because both are the same seat and the bracket has no rule without it. It is one question and does
     not split.
  3. *Whether the answer contradicts what is settled.* `nfdr.md` QC-82 says a browser whose start press
     missed on every launch prints, on its failure line, "the version the browser reports and, for
     WebKit, the library's release". The release line's own text says that "a browser that did not
     start gets no release line, and its failure line stands in its place", so the failure line carries
     what the release line would have told the reader, which is how the reader learns to rebuild. The
     carried grammar's "Parentheses appear only in the summary's '(unassigned)'" is general, and the
     pattern's release-line bracket is specific, so the carry section's own rule, that this document's
     rule governs where the two meet, decides it. RN-11 refuses two spellings of one value, and the same reasoning
     covers a release spelled one way on the release line and another on a failure line. The limit
     that no line says a release is current carries over.
  4. *Whether it holds on the failure paths.* *Empty:* a browser that failed before any launch drove no
     release, so its line names none, and QC-82 says it prints no count either. *Absent:* where the
     driver reports no version the run knows none, so the line names none and carries no empty phrase
     such as "the release it drove is ." *Stale:* the release is the last launch's, read when the miss
     was found. *Concurrent:* one failure line per browser. *Refused:* not reached. A line that names no
     release, such as the line after a miss followed by another failure, is outside the answer, and QC-82
     does not require one there.
  - *What the fold adds.* One sentence to the formula that a failure line for a press that missed on
    every launch names the release the run drove, and one that wherever a line in the pattern names a
    release, it is spelled as the release line spells it.

### 3.4 — "launch" has no row in Terminology

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write the verbal language
- **Verdict:** answered
- **Why:** Add the row. The item carries no draft, so it is answered from scratch. Four checks, in
  order:
  1. *Whose it is.* One term per concept, with the rejected names recorded, is this seat's own work. The
     item asks no product question, because a launch is not a start and not a run.
  2. *Whether the question holds.* It does. The product prints "launch" on every release line
     (`tests/e2e/releases.py`, `launch_count`) and in two failure lines (`StartPressMissed`,
     `LaunchFailedAfterMiss`), and § Terminology has no row. The occurrence bar is met.
  3. *Whether the answer contradicts what is settled.* I searched tracker17's `CONTENT.md`, which this
     document carries at version 22, for "launch" on 2026-11-24 and it never appears, so the row
     collides with no carried term. The word does not clash with "start": the pattern says "didn't
     start" for a browser's outcome after its launches, and a launch is one go at it. RN-19's ban holds
     as the row's note states it. On the release line the count says how many and nothing about why.
     On a failure line the missed press is the cause the run established, so the line says it. This is
     not a conflict, because the ban is on the release line's count.
  4. *Whether it holds on the failure paths.* *Empty:* one launch is "1 launch", never "once". *Absent:*
     a browser that made no launch prints no count. *Stale:* not reached. *Concurrent:* each browser's
     launches are its own. *Refused:* not reached.
  - *The rejected words.* "Attempt", "try" and "retry" say why a launch was repeated. "Run" is already the
    whole end-to-end run. "Start" would name a browser's outcome, a launch and the reader's act in one
    word. "Session" names a mechanism, which the voice's own rule avoids.

### 3.5 — No rule says whether the three-sentence limit reaches the end-to-end run's lines

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write the verbal language
- **Verdict:** answered
- **Why:** Yes, the limit reaches them, and the pattern already says so. The item carries no draft, so
  it is answered from scratch. Four checks, in order:
  1. *Whose it is.* A sentence limit is a rule about the product's words, so it is the Content
     Manager's, and nothing in the answer binds a person outside this document.
  2. *Whether the question holds.* Its premise is partly mistaken, and the answer names that. The item
     says no rule says whether the limit reaches the lines, but the pattern's own sentence says its
     sentences "follow the grammar rules above and the carried ones", and one carried rule is "at most
     three sentences", with no sentence over 20 words. The question is still worth answering, because
     the product's lines do not meet it, and a reader cannot tell whether that is the lines' defect or
     the rule's.
  3. *Whether the answer contradicts what is settled.* It agrees with the pattern's own words and with
     RN-15 and RN-18, which say no string was read against the pattern, so a line over the limit is
     what a change that publishes text finds out, and nothing here edits one. § Scope already puts the
     verbatim message of a browser, runtime or framework outside the pattern, so the limit counts the
     sentences the run writes about a browser. It agrees with my answer to 3.1, whose example line is
     three sentences of 18, 11 and 12 words, and with 3.3, where the release adds three words to the
     second.
  4. *Whether it holds on the failure paths.* *Empty:* a line with no cause has nothing to count.
     *Absent:* a line with no launch fact carries no launch sentence. *Concurrent:* one line per
     browser, counted alone. *Refused:* not reached. The case that bites is a line whose cause already
     takes three sentences. The answer puts the count inside one of them, within 20 words, and never as
     a fourth. For the line after a miss, a cause that takes two sentences, such as "didn't start" and
     "the message its start ended with is printed after this line", leaves exactly one for the launch
     sentence, which the product writes in 20 words.
  - *What would have tipped it.* A case where three sentences cannot carry the step a reader must take.
    I counted `WebKitNotInstalled` in `tests/e2e/failures.py` at seven sentences. Whether three can carry
    all it says is not decided here and is for the change that rewrites it, which records any shortfall
    in `change_text.md` as a finding for this seat. A limit relaxed for these lines on a guess about
    that one message would be a rule written for one string.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

- **products/tracker18/docs/architecture_open_issues.md** — **appended** — companion to `adr/` and `nfdr.md`, landed in commit `b81fd094`

## Launchers owed

- **products/tracker18/docs/CONTENT.md** — `<CORE>/launchers/skill/launcher.sh product-content tracker18`
- **products/tracker18/docs/architecture_open_issues.md** — `<CORE>/launchers/companion-self-answer/launcher.sh tracker18 architecture`
