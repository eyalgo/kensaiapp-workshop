# FDR decisions — ka-desk

This file holds each decision a rule of ka-desk's FDR (`products/ka-desk/docs/fdr.md`) traces to that
no document the Principal PM read states. Each entry gives the decision and its basis. A basis is
either the derivation written down, or the item in the FDR's open-issues file
(`products/ka-desk/docs/fdr_open_issues.md`) through which the owner confirms it. An entry is never
renumbered or removed, because a rule's trace cites it by number.

## D-1 — The header says "Resting" whenever nothing waits and no walk runs

**Decision:** When nothing waits on the owner and no walk runs, the header states "Resting". That
holds whether or not a seed is picked or a station is open.

**Basis:** Not derivable, so it is a choice for the owner to confirm (companion § 2.1). The three
reference screens show three header words, for three states. The resting screen uses "Resting" for a
project with no seed picked, and its panel says "The project is resting". A project with a seed
picked and no walk running has no reference screen and no word in the PRD. "Resting" is the nearest
of the three words, because nothing moves and nothing waits.

## D-2 — The ask to pick names no seed, and a seed row shows its path

**Decision:** "Ask the PM to pick" asks the PM to choose a seed. The owner does not name the seed.
Choosing a seed in the list of seeds not yet picked shows that seed's file path and does not pick it.

**Basis:** Not derivable, so it is a choice for the owner to confirm (companion § 2.2). The PRD's use
case says "The owner asks the PM to pick one", and the resting screen's button is "Ask the PM to
pick", with no seed named. On every reference screen the seeds are buttons, and nothing says what
they do. The PRD's rule that the screen points at a file by its path gives them one use that adds no
new move.

## D-3 — A move asked for is withheld until it lands, is refused, or ka-desk restarts

**Decision:** While a move is asked for and not yet shown done, the same move is not offered again.
It is offered again once the disk shows it done, once it is refused, or once ka-desk is started
again.

**Basis:** Not derivable, so it is a choice for the owner to confirm (companion § 2.3). The PRD says
the same move is not offered again "until then", meaning until the disk shows it, so one press cannot
start two runs. It does not say what happens when the run behind a move dies and the move never
lands. Read alone, the PRD's rule would then withhold the move for good. ka-desk remembers only the
instances and the last project between starts (PRD § Data & Privacy), so a restart clears the record
of the ask. That gives the owner a way out without a new control.

## D-4 — Stopping a walk asks for one confirmation

**Decision:** "Stop the walk" asks the owner to confirm once before the stop is asked for.

**Basis:** Not derivable, so it is a choice for the owner to confirm (companion § 2.4). No document
read says whether a stop is confirmed. A stop ends a run in the middle of a change, while every other
move starts work rather than ending it. This suggests that a mistaken stop costs more than a mistaken
start, so only the stop is given a confirmation.

## D-5 — A path is shown exactly as on disk, in full

**Decision:** A path is shown and copied exactly as it stands on disk, in full from the root of the
computer's file system. A path keeps the journey model's Japanese folder names, which the plain-words
rule does not reach.

**Basis:** Not derivable, so it is a choice for the owner to confirm (companion § 2.5). The finish
line counts opening a file whose path ka-desk gave as part of the design, so the path must open the
file. A path that was rewritten into plain words, or cut short, would not open anything. The PRD's
plain-words rule speaks of the words on the surface, and the journey's folders carry Japanese names
on disk, so the two rules meet only inside a path.

## D-6 — A part the journey server does not give says it cannot be read yet

**Decision:** A part of the project view whose content the journey server does not give states that
it cannot be read yet. It never states that it is empty. The header never states "Resting" or "Walk
running" as though nothing waits, when the server cannot say what waits.

**Basis:** Derived. The PRD's goal is that "the screen tells the truth about the disk"
(PRD § Goals). Its gate says the parts the server does not give "are not offered, and the rest of
the screen works without them" (PRD § Gates & External Dependencies). Its project view says a part
"keeps its place" (PRD § Core Features). So the part stays in its place, and the only true thing it
can say is that it cannot be read. "Nothing waits on you" would claim a reading the server did not
give.

## D-7 — A waiting definition document is answered in its file, not in ka-desk

**Decision:** For a definition document whose open questions wait on the owner, ka-desk shows the
document, how many items wait and the file's path. It offers no answer for it. The owner answers in
the file.

**Basis:** Not derivable, so it is a choice for the owner to confirm (companion § 2.6). The PRD's
*Answering in the app* speaks of "a waiting question" without saying whether a document's items are
among them. The CPO's draft in the PRD's second round said ka-desk would carry such answers "the same
way" (`products/ka-desk/docs/trail/prd/cycle-2.md` § 2.3, rationale). The PRD as settled states only
what is shown for a document: which document, how many and the path. The finish line, settled after
the PRD, reads it this way, and names answering a document's open questions as work left in a
terminal "because ka-desk shows only the file's path".

## D-8 — Dropped seeds are counted apart from the trail

**Decision:** Seeds that were dropped are counted apart from the trail, labelled "dropped", and each
is reachable by name in the same way as a trail entry.

**Basis:** Not derivable, so it is a choice for the owner to confirm (companion § 2.7). The reference
screens' trail summary reads "6 seeds · 9 stations · 7 changes sealed · 1 dropped". The PRD's word
"trail" means "the record of seeds, stations and changes already finished", and a dropped seed was
not finished. Counting dropped seeds apart keeps what the material shows without stretching the
PRD's word.

## D-9 — Adding a folder that is not an instance is refused

**Decision:** When the owner chooses a folder that the journey server does not accept as an instance,
nothing is added to the list, and the screen says the folder is not an instance.

**Basis:** Not derivable, so it is a choice for the owner to confirm (companion § 2.8). The PRD says
how a listed instance whose folder "is not an instance" is shown, but not what happens when such a
folder is first chosen. ka-desk holds no rules of its own about what an instance is (PRD § Core
Features, *Every journey move from the screen*), so the server is what can tell.

## D-10 — Nothing beyond the instances and the last project is kept between starts

**Decision:** ka-desk keeps the list of instances and the project last open between starts, and
nothing else. The "Pause motion" control starts off on each start.

**Basis:** Not derivable, so it is a choice for the owner to confirm (companion § 2.9). The PRD lists
what ka-desk keeps on the computer, and deleting it is "deleting one local setting" (PRD § Data &
Privacy). Keeping the pause control's state would add a second setting the PRD does not list. An
owner who needs motion off every time has the operating system's reduced-motion setting, which
ka-desk honours on every start.

## D-11 — No view that follows a run's own output

**Decision:** ka-desk offers no view that follows a run's own output. The running screen's "Follow the
run" button is not built. The running part itself follows the change step by step.

**Basis:** Not derivable, so it is a choice for the owner to confirm (companion § 2.10). The running
screen shows a "Follow the run" button, and nothing says what it opens. The PRD says the journey
server "does not follow the run" (PRD § UX Notes) and that ka-desk is not a document reader (PRD § Out
of Scope). A view of a run's output would need both, so the PRD's reading is drafted.

## D-12 — The finish line part shows the conditions it is reached by, where the server gives them

**Decision:** The finish line part shows the finish line's statement, and, where the journey server
gives them, the names of the conditions the finish line is reached by.

**Basis:** Not derivable, so it is a choice for the owner to confirm (companion § 2.11). The
reference screens show the finish line's statement with four short names beneath it, taken from
tracker18's finish line. The PRD names only "the finish line". ka-desk's own finish line names two
conditions too (`system/projects/ka-desk/finish_line.md` § Reached when both of these hold), so the short names are not peculiar to one project. They depend on the journey server
giving them, which its gate does not yet list.
