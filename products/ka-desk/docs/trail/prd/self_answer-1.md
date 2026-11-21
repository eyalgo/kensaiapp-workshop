# Self-answer report — PRD.md

## Header

- **Companion:** products/ka-desk/docs/PRD_open_issues.md
- **Document:** products/ka-desk/docs/PRD.md
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-21
- **Sources re-read:**
  - The journey server's own description, the shared core's `tools/kensaiapp_journey/server.py`
    (its module docstring). It lists two reading tools, `read_journey` (picked seed, its stations,
    the trail, the open stations, each with its path) and `read_change_step`, and eleven move tools:
    seed pick, stations from a seed, a blind review of stations, open a station, open a change,
    refine the route, drop a change, retire a station, retire a seed, answer a retired seed, and
    seeds from the product's documents. It has no tool for the seeds not yet picked, the finish
    line, what waits on the owner, starting or stopping a walk, carrying an answer, or which moves
    the journey can take now. A move's outcome `started` "means the run was started, not that the
    move was made".
  - The shared core's `tools/kensaiapp_journey/change_step_reading.py` (its docstring): "A walk the
    file shows as running may have no launch left alive. This module reads the file alone, and it
    does not check."
  - The shared core's `tools/kensaiapp-panel/hooks/register.tsx`, line 9: `REFRESH_MS = 15_000`.
  - The shared core's `tools/reporters.py` (its header): KensaiApp's watcher waits for a launched
    run to stop, then sends a message saying what the run produced.

## Items worked

### 2.1 — The order things stand in on the project view

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The order is right, and the draft undersells its ground. It says no ruling of the
  owner's stands behind anything past "what waits first". But the owner approved the look on
  2026-11-19 (the material folder's README, first line), and all three reference screens lay the
  screen out in this order: "Waiting on you" or "Next move" leads, then "Running now", then the
  station with "Reached when", then "Seeds not yet picked", then "Walked so far". So the approved
  look is a ruling behind the order. What the draft does not cover are two failure paths. The
  empty case: the running screen keeps the "Waiting on you" panel and fills it with "Nothing waits
  on you", so a part with nothing in it keeps its place and says so rather than vanishing. The
  large case: at 28 seeds and 79 trail stations (the brief § *The view must hold for small and
  large projects*), the fourth and fifth parts could push the first three down. The reference
  screens already show the trail in short form ("6 seeds · 9 stations · 7 changes sealed", with
  "Open the trail"), and the PRD's bar "every seed and every trail entry can be found by name"
  still has to hold. So the addition is: short form, every entry still reachable by name, never
  pushing the first three parts off the screen.

### 2.2 — What counts as "waiting on you"

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The third kind holds. An item in a document's open-questions file waits on the owner
  exactly as a stopped step does: only they can answer it, and nothing shows it to them today. It
  stays inside the owner's own scope: they named "a step that stopped with a question, or a choice
  only they make" (interview 1.4), and a companion item is a question only they answer. It does not
  break "not a document reader" (interview 1.5), as long as ka-desk shows the document's name, the
  count and the file's path rather than the file. What the draft leaves loose is when such a file
  counts. Stale case: the producing skill removes the file when its round finishes clean, and an
  unattended answer run (like this one) can fill its slots. So the entry counts only while the file
  exists and holds an item with no answer, and it leaves the list when that stops being true.
  Absent case: the journey server gives none of this today (server description, re-read above),
  so it belongs in 3.1's list. Decided together with 3.1.

### 2.3 — You answer a waiting question in the app itself

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The draft's reading is the right one. The owner said "see what waits on them … and
  answer it" (interview 1.4), and ka-desk must never write in a journey folder itself (1.5), so the
  answer has to travel through the journey server to the role that asked. Showing only the question
  and a path would fall short of "answer it". The draft only covers the case where everything goes
  well. Stale and concurrent: the owner may answer the same question from a terminal while the
  screen still shows it, so the answer is offered only while the question still stands on disk.
  Refused: the role may refuse the answer, or the question may be gone by the time it arrives, and
  the owner's text must not be lost. Started is not made: the server reports `started` and not that
  the move landed (server description), so the screen says "sent" until the disk shows the answer
  taken. That matches the PRD's own bar "Never ahead of the disk". Absent: with the server out of
  reach, no answer is offered, as in 2.7. Carrying an answer is not something the server can do
  today. That is already in 3.1.

### 2.4 — "Within a couple of seconds" means 2 seconds

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** 2 is the plainest reading of "a couple of seconds" (interview 1.6). The brief listed
  the number as still open (§ *What is still open*), and the owner's interview answer, given after
  the brief, settles it in words. This run only turns those words into a number, and the number
  binds nothing but this document. The 15-second panel figure was re-read at its source
  (`REFRESH_MS = 15_000`). The draft does not say where the 2 seconds start, and it does not say
  the bar holds at the large size. A bar that holds only on tracker18 would fail where the PRD
  says it must hold. So the addition says the time runs from the change on disk to the change on
  screen, on both project sizes. I was close to leaving this for the owner, since the brief named
  it as theirs. What tipped it is that the owner has since answered it in their own words.

### 2.5 — When the bars are read, and the two bars I added

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** A goal with no date cannot fail, and four weeks is long enough to cover several walks.
  "Never ahead of the disk" follows directly from the server returning `started` and not "made"
  (server description, re-read). The draft has one hole: until the work in 3.1 is done, the moves
  to start or stop a walk and to answer cannot be made from ka-desk at all. A four-week window
  begun before then would fail by construction and say nothing. The PRD already says the first
  release meets the PRD only once 3.1 is done, so the window starts from that release. The second
  addition makes a failure useful. The bar is all or nothing, so each time the owner leaves ka-desk
  for a journey, the move or the view is noted, and a miss names what is missing. Check against the
  owner's other words: in the finish line's open questions, the owner says it is done "when I
  rarely need to use the terminal". That is a softer bar for the whole bigger app, not for this
  first version's four weeks, and the PRD bar is about journey work only. So I kept "neither the
  panel nor a terminal for a journey". If the owner reads "rarely" as their bar for this version
  too, that is the sentence to change.

### 2.6 — The limits on motion

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** Two of the three limits are the owner-approved look (material README rules 4 and 5),
  and "never a silent redraw" serves the goal that what waits is never missed. The three limits
  contradict each other in one case. With motion stopped, "a change is shown as a movement" can no
  longer hold, and a change would then happen silently, which is what the first limit forbids. The
  addition settles that case: with motion stopped, a change is still marked, without moving, with
  its word beside it, as the look's rule "a colour never carries a meaning alone" already requires.
  These are requirements, not taste: how the mark looks is the design's call, made where the
  design is made.

### 2.7 — What the screen shows when things go wrong

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** Each state follows from how the server behaves, and both claims the draft rests on were
  re-read at their source. A move tool returns `started` "not that the move was made". The step
  reader "does not check" that a run is alive. Two failure paths were not reached. Concurrent: a
  started move stays off the disk until its run writes it, so if the same move were still offered,
  a second press would start a second run. Absent: the server does not follow a run's end, so
  ka-desk can never say "failed". The most it can honestly show is how long ago the move was asked
  for, which lets the owner judge a run that has gone quiet. A missing instance or project folder
  is covered under 2.9.

### 2.8 — Where it runs, how it starts, and who it is offered to

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed
- **Why:** The draft holds, and its ground can be made firmer. The brief lists "whether the first
  release has the Tauri shell, or the local web surface alone" as still open (§ *What is still
  open*). The owner's interview answer "Desktop" (1.9), together with the shape they chose, settles
  it at the product level as a window of its own. The brief's own table puts the shell itself in
  the architecture record, so the PRD should say "a window of its own" and nothing about how it is
  built, which is what it does. "One command" is run from a terminal, which is what the "terminal"
  in the owner's "Desktop / terminal" covers. "Not published as a package and not sold" agrees with
  this instance's statement that the workshop is for reading and need not work for someone who
  clones it (`kensaiapp.md` § *What this is about*). Nothing was added, so the verdict is a plain
  confirm.

### 2.9 — What it remembers on your computer, and copying a path

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** Switching across instances (interview 1.4) needs a list of where they are, and one
  local setting is not the database the owner ruled out (1.5). The draft only covers the case
  where the list already exists. Empty: on first use the list has nothing in it, so the owner adds
  an instance by choosing its folder. Saying that this is not "creating an instance" keeps it clear
  of the exclusion in 1.5. Stale: an instance folder can move or be deleted, or a chosen folder may
  not be an instance (the journey server refuses a call for a root that is not one, per its
  description). Such an entry is marked as missing and is not silently dropped, so the owner sees
  why it no longer opens. The project last open can vanish too, and then ka-desk opens on the list.

### 2.10 — A move is offered only when the journey can take it

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** overridden
- **Why:** The draft had ka-desk decide for itself which moves the journey can take ("no 'pick a
  seed' while a seed is picked"). That conflicts with something settled. The brief, as a
  consequence of the owner's ruling of 2026-11-20 and not as a proposal, says the app "holds no
  second copy of the journey's rules" (§ *The app is a Rust core with a web surface in a Tauri
  shell*). The PRD's Assumptions make the server "the one way in". Working out a move's
  precondition from the journey's files is exactly such a copy, and it drifts the day a skill's own
  precondition changes. The aim stays the same, which is never to offer a move the journey cannot
  take. Only the source changes: the server says which moves are open now. The server does not say
  this today (re-read: its move tools return only `started` or `refused`, and the refusal comes
  from the launcher, not from the journey's state), so it joins 3.1's list. Until then this part
  waits on 3.1, like the others there. I was close to confirming the draft and treating the
  duplication as small. What tipped it is that the brief states the rule as a consequence of an
  owner ruling.

### 2.11 — Two exclusions I drew: no notifications, no use away from your computer

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed
- **Why:** Both exclusions hold. The draft's reason, keeping to one screen, is weaker than the
  real one. KensaiApp's watcher already sends a message when a launched run stops, saying what it
  produced (`tools/reporters.py`, its header, re-read). A step that stopped with a question already
  reaches the owner outside ka-desk, so the goal "never missed" is not left without cover when the
  window is out of view. No remote access follows from the PRD's own Data & Privacy line, "Nothing
  about the owner's projects leaves the computer", and from one owner on one computer (interview
  1.5). No case was added, so the verdict is a confirm, with the stronger reason recorded.

### 2.12 — Everything can be done with the keyboard

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The approved look covers colour and contrast and says nothing about the keyboard, and an
  app the owner runs all day should not need the mouse for its main actions. Being able to reach
  everything with the keyboard is not enough on its own. If the keyboard's first stop were the
  header and the waiting item came tenth, the goal "what waits is first" would hold for the eye and
  fail for the keyboard. So the addition is that focus is always visible and the first stop is what
  waits. This is a requirement. How focus looks is the design's call.

### 2.13 — The journey server exists now; the brief says it does not

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed
- **Why:** Re-read at the server's own description on 2026-11-21 (Sources, above). It gives what
  the PRD's Dependencies section says it gives: the picked seed and its stations, the trail and
  the open stations, each with a path, the steps a walk waits on, and the seed, station and change
  moves. The brief is a dated proposal ("Written: 2026-11-19 … Changed: 2026-11-20"). Its line that
  the server "does not exist yet" was true when it was written, so the brief records the state of
  that day, and it is not owed a change for it. The PRD is right to say the server exists.

### 3.1 — The journey server gives the rest of what ka-desk needs

- **Bucket:** 3. Directives — an external action the owner confirms as a gate
- **Verdict:** confirmed with addition
- **Why:** Re-read at the source: the server still gives none of what the item lists (no tool for
  the seeds not yet picked, the finish line, what waits, starting or stopping a walk, or carrying an
  answer). The directive is right about who performs it, since this project cannot change the
  shared core, and about what it gates. Two answers above add to what the server must give, and
  were decided together with this one. 2.2 needs the definition documents whose open questions
  wait on the owner. 2.10 needs which moves the journey can take now. This run confirms what the
  gate holds. Whether and when the owner does the work stays theirs, and the "Performed?" field
  ("not yet") was already filled and was left as it stood.

## Left for the owner

None this run.

## Skipped

- **§ 1 Open issues** — the section holds no items ("None.").
- **§ 4 Raised from downstream** — the section holds no items.
- **3.1 "Performed?" field** — already filled ("not yet"). It records whether the owner has done
  the work, and only the owner can change it.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/PRD.md** — `<CORE>/launchers/skill/launcher.sh product-prd ka-desk`
