# Self-answer report — UXD.md

This report records how a `companion-self-answer` run answered the UXD's open-issues file in the
owner's place, with nobody present. The UXD is ka-desk's experience document, which the CDO writes
from the PRD. Two items were open. This run confirmed one with three additions, and left the other
for the owner with the answer it would have given.

## Header

- **Companion:** `products/ka-desk/docs/UXD_open_issues.md`
- **Document:** `products/ka-desk/docs/UXD.md`, version 3
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-03
- **Sources re-read:** None. Both answers rest only on documents in this repository: the UXD
  (version 3), the PRD (version 6, § UX Notes and § Gates & External Dependencies), the SRS
  (version 3, FR-29, FR-32, FR-34, NFR-16, AC-18, AC-21 and RN-23), the PRD's and the FDR's
  open-issues files, and this trail's earlier reports, each read on 2026-12-03. Neither answer leans on
  what the journey server gives today, only on the PRD listing what waits and the check that a run is
  alive as separate gated items.

## Items worked

### 2.10 — When the journey server gives some kinds of waiting item and not others, the header counts what it is given

- **Bucket:** 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The draft is right. A count of the kinds ka-desk is given is true for what it counts, and
  the header never reads "Resting" while ka-desk cannot know that nothing waits. Three additions came
  from the failure paths. Without them, Part 1 would contradict the header on the same screen, the
  very fault the answer to 2.7 was written to remove.

  **Check 1, the seat.** The change lands in this UXD: UX-S3, UX-I17 and UX-I18. It binds only the
  experience document's agreement with the SRS and with itself. It commits nothing to a person, money
  or a risk. The approved look draws only its three reference screens, and none of them shows a
  server that gives part of what waits, so the answer departs from nothing in it. I can name no ground
  I cannot see. So I answered it in the owner's seat.

  **Check 2, the draft.** It holds for the reason it gives. The case is real: the PRD's gate list names
  what waits on the owner (a stopped step's question, a choice only the owner makes, a definition
  document) as one gated item, and "whether a walk that reads as running still has a live run" as
  another (PRD § Gates & External Dependencies). A gone walk is a waiting kind that rests on that
  second item (SRS FR-34; UXD UX-F8). So a server can give gone walks without stopped questions, or
  the reverse. ka-desk offers each part by what the running server gives (SRS NFR-16), and AC-18
  tests it against a server lacking each gated capability in turn. The draft's argument against
  marking the count as short ("1 waiting on you · more may wait") also holds. Any count above nought
  already brings the owner to ka-desk, and Part 1, the first thing they read there, names what it
  cannot show. A count of nought never reads "Resting". A mark on the header would stand on every
  screen of every instance whose server lacks a kind, so it would soon be read past.

  **Check 3, the settled record.** The SRS agrees. Its FR-32 puts "<n> waiting on you" before "Walk
  running" in the header's order. Its sentence for a server that does not give what waits says the
  header "never reads 'Resting'", and goes on with the words that stand in for "Resting". It does not
  replace the count. Its RN-23 reads "what waits on the owner" as every kind FR-34 counts, so the
  header does not read "Resting" while any kind is not given. That is the draft's rule. The answer to
  2.7 already in the UXD (UX-I17, RN-26) is extended and not changed. The FDR's open item 2.1
  (`fdr_open_issues.md`) proposes the same sentence as the SRS, and it reads the same way. So no other
  document is owed a change. What would have tipped me to raise one on the SRS: if FR-32's sentence
  for a server without what waits replaced the whole order rather than only "Resting". Then the
  header would read "Walk running" over a waiting stopped question. I read it the other way, because
  of its colon after "never reads 'Resting'".

  **Check 4, the failure paths.** Three additions came from here.
  - *Empty, of the given kinds.* The draft has Part 1 show the items of the kinds it is given, with a
    line for each kind it cannot show. It does not say what Part 1 reads when none of the given kinds
    has an item waiting. UX-S3's empty state would then read "Nothing waits on you", the very claim the
    header refuses to make in the same case. So Part 1 never reads "Nothing waits on you" while a kind
    is not given. Its first line says that nothing ka-desk can show waits, such as "Nothing waits on
    you that ka-desk can show", above the lines naming each kind it cannot show yet. UX-I14 puts focus
    on "Nothing waits on you" when nothing waits, so in this case focus starts on that line instead.
    UX-F1 step 6 has "Nothing waits on you" take the first place when the last item leaves, so in this
    case that line takes it. The final words are `CONTENT.md`'s.
  - *A line that is not an item.* A line naming a kind ka-desk cannot show stands in Part 1, the part
    that carries the colour and the strongest motion of what waits (UX-I7, § 9). It is not a waiting
    item. It is not counted, and it takes neither that colour nor that motion. Otherwise the most
    prominent moving thing on the screen would point at something the owner cannot act on.
  - *Stale, a kind that arrives.* The server can start giving a kind while ka-desk runs (SRS NFR-16).
    Then that kind's line leaves, and its items join Part 1 and the header's count. Each is a change of
    state with its movement and its word (UX-I8), and a new waiting item is announced (UX-A9). The UXD's
    rules already reach this. The addition only names the case, so a builder does not have to work it
    out.
  - *Absent, the check that a run is alive.* When that check is not given, a gone walk shows as
    running, as the disk reads it (UX-F8). The header then reads "Walk running", which is true of the
    disk. The UXD has already settled this.
  - *Absent, the server.* With the server lost after a reading, the header and Part 1 keep that
    reading's words, marked old (UX-S2, UX-I9). This is already settled.

  This answer and the one left for the owner on 2.1 do not touch. 2.1 is about a project that is
  resting, and a project whose server does not give every kind can never be known to be resting.

## Left for the owner

### 2.1 — On a resting project, "Nothing waits on you" keeps the first place, and the next move comes second

- **Bucket:** 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override
- **Verdict:** left for the owner
- **Why:** Either answer departs from something only the owner may change. The PRD keeps every
  departure from the approved look for the owner by name: "Neither departs from the approved look
  without the owner's word" (PRD § UX Notes, *The look is the approved look*). The approved look's
  resting screen drops the waiting part and puts "Next move" first. The UXD keeps "Nothing waits on
  you" first, so confirming the draft is that departure. Overriding it breaks the PRD's rule that an
  empty part keeps its place, which then needs an exception the PRD does not hold. The ground I cannot
  see is named: the owner's own call on the approved look, which the PRD reserves to them.

  Nothing this item rests on has changed since three earlier runs left it (`trail/uxd/self_answer-1.md`,
  `self_answer-2.md` and `self_answer-3.md`, § 2.1). The PRD is still version 6. Its rule that an empty
  part keeps its place still cites round 2 as the owner's (PRD § Core Features, *The project view*),
  though a stand-in gave every answer in that round. The correction is answered on the PRD's
  open-issues file and not yet folded (`PRD_open_issues.md` § 2.2). The UXD's version 3 folded three
  other answers and left this item as it stood. So neither side of the item rests on the owner's word
  yet, and a stand-in confirming it would make the call the PRD keeps for the owner.

  The answer to 2.10 on this run does not depend on this one, as its own entry says.
- **The answer I would have given:** confirm. Keep "Nothing waits on you" first on a resting project,
  with "Nothing is running" and the next move second. Four reasons, strongest first. First, the PRD
  puts the keyboard's first stop on what waits (PRD § UX Notes, *Readable for everyone who uses it*).
  A waiting part that is always there keeps that stop, and the screen's top left, in one place in every
  state (UX-I14). Second, the approved look's running screen already keeps the empty waiting part with
  "Nothing waits on you", and the PRD names that state from it (PRD § UX Notes, *A walk runs and
  nothing waits*). So the resting screen is the one that differs from the other two. Third, the
  approved look's resting screen as a whole is a sample: tracker18 had a seed picked that day
  (`docs/proposals/2026-11-19_kensaiapp-management-app/material/README.md` § *What in the reference
  screens is real and what is a sample*). Its layout was approved, but it was not drawn from a project
  that was resting. Fourth, if a resting project then gets a waiting item, the first panel would
  change to a different kind of panel. That is a bigger change on screen than an item appearing in a
  place that was already there.

  What would make me override: the owner wanting the resting screen to read as an invitation to act,
  with the next move as the most prominent thing. The PRD allows that, because its bar *What waits is
  first* applies only when something waits. If the owner overrides, the exception goes into the PRD's
  § UX Notes first, as the item says.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/UXD.md** — `<CORE>/launchers/skill/launcher.sh product-uxd ka-desk`
