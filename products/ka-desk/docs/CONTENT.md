---
name: ka-desk
omitted: {}
---

# CONTENT — ka-desk

**Status:** Settled
**Owner:** Content Manager
**Version:** 6 — follows PRD version 11 and UXD version 9: the words of the instance screen, the names at the top that say where the owner is, a header that says both what waits and that a walk runs, one stop for the change's own walk, and a stone's state said in words to screen readers only (RN-13 to RN-18). Version 5 added one exception to three rules: a step's name on a stone of the project screen takes a plain form (RN-12); version 4 folded the stand-in's answer on when a kept step may be called `done`.
**Inputs read:** CONTENT Settled (version 5, baseline) · answered CONTENT companion no status line, retired whole to `trail/content/cycle-4.md` · content answer trail and self-answer reports no status line · PRD Settled (version 11) · UXD Settled (version 9) · product string corpus and item-mark calculation no status line (it does not yet hold the instance screen's words) · DESIGN Settled (version 14), SRS Settled (version 8), SDD Settled (version 12), FDR Settled (version 14), NFDR Settled (version 14), searched for collisions · architecture decisions and FDR decisions no document status line, ADR index and records, code-quality and threats text searched for collisions · finish line no status line · project card and doctrine no status line · voice direction Settled (version 2) · voice restrictions Settled (version 2)

This document sets the rules for everything ka-desk says to a person. Use it to write and review labels, instructions, messages and text read aloud by assistive technology.
Examples illustrate rules; they do not specify a screen's final copy. `UXD.md` defines the experience, `PRD.md` defines product meaning, and `DESIGN.md` defines visual treatment.
The five choices governing this language were confirmed by a stand-in, not the owner (`trail/content/cycle-1.md` §§ 2.1–2.5).

## Voice

ka-desk speaks as a tool beside its owner, reporting what it can establish and naming the next available action.
It must address the owner as **you**, name itself as **ka-desk** when a subject is needed, and never speak as **we** or **I**.
It must separate a request from its result, and missing information from an empty result.
When no narrower rule applies, write the smallest true statement that helps the owner decide what to do.
This voice was confirmed by the stand-in, not the owner (`trail/content/cycle-1.md` § 2.1); its basis is the truth and action requirements in `PRD.md` §§ Goals and Core Features.

**Conversational or casual:** conversational, not casual. Use ordinary speech and contractions; do not use jokes, slang, congratulations, emojis or exclamation marks in authored interface text.
This register was confirmed by the stand-in, not the owner (`trail/content/cycle-1.md` § 2.2), because a stopped question needs an answer rather than a performance.

The following examples use the approved references or `UXD.md`'s example strings. Revisions and additional examples are proposed illustrations, not observed running software.

| We do | We are not | On a real string |
|---|---|---|
| Name the object and action in a control. A role-owned action must name the role being asked. | A command palette that expects the owner to supply all context. | Reference: `Ask the PM to pick`; not `Execute`. PM means the project manager, the role that manages the project's journey (`PRD.md` § Key Use Cases, 4). |
| Name only the state the reading supports. Use a qualification when waiting information is incomplete. | A reassuring assistant that offers a broad all-clear. | UXD example: `Nothing waits on you that ka-desk can show`; not `All clear` (`UXD.md` UX-S3). |
| Say what the owner can do with the item, without commentary on their progress. | A coach that celebrates each completed task. | Reference: `Open the trail`; not `Great work! See how far you've come`. |
| State an unavailable connection as an observation. Never add a guessed cause. | A diagnostic console that turns every interruption into an explanation. | Proposed for UX-F9: `ka-desk can't reach KensaiApp's journey server`; not `Your network is down`. |
| Keep labels literal even when their objects have a scene metaphor. | A game that extends its scenery into instructions. | Reference: `Seeds not yet picked`; not `Ideas waiting to set sail`. |

Do not praise ka-desk, its design or its effects in interface text. A state message must report an event, an available action or a limit on what can be shown.
Do not add an explanation where the existing label and state already answer what happened and what comes next.
Do not add a network-loss notice for typeface fallback: the UXD expressly requires no such notice (`UXD.md` UX-I21).

## Tone

**Across answering a stopped question:**

| Moment | Tone, and how far | Why it changes here |
|---|---|---|
| Question appears | Name the step, then show its question without an added urgency slogan. | The owner has to understand the decision before acting (`UXD.md` UX-F1). |
| Owner writes | Label what to enter and name the receiving role. Do not interrupt with encouragement. | The text is still the owner's draft (UX-S3a). |
| Answer sends | Use present progress for transmission. Do not say the question is resolved. | Sending is distinct from being taken (UX-S3a). |
| Answer is sent | Name the recipient in the past tense. Keep acceptance out of this acknowledgment. | The disk must establish that it was taken (UX-F1). |
| Answer is taken | State that outcome once, with the receiving role. Do not celebrate. | The question can now leave what waits (UX-F1). |
| Answer is refused or answered elsewhere | Lead with which happened. State the known reason and the status of the draft; name the available recovery. | The owner needs to know whether to edit, copy or send again (UX-S3a). |
| Server is lost while writing | Name the unavailable server and explain why sending is unavailable. Say the draft is kept for this session. | The owner must not mistake a connection loss for a lost answer (UX-I6, UX-I9). |
| Owner quits with unsent text | Ask a literal question naming the text that quitting loses. Name both actions. | Quitting crosses the session boundary (UX-I6). |

**Across the lifecycle:**

| Stage | Tone, and how far | Why it changes here |
|---|---|---|
| First run | Explain the requested folder in one sentence before asking the owner to choose it. Define an instance as a KensaiApp folder containing projects. | Setup must be understandable without a terminal (`UXD.md` UX-F6, UX-S10). |
| Habitual use | Use the approved terms and short state labels. Do not repeat setup explanations. | The project view is read at a glance (UX-U1, UX-S1). |
| Failure | State the affected action and observed result, then the known next action. Do not apologize repeatedly or blame the owner. | The recovery must be distinguishable from the failure (UX-F9, UX-S3a). |
| Recovery | Name what is available again. Do not declare the whole project healthy. | One recovered capability does not prove all capabilities available (UX-I10). |
| Leaving or removing | Name what is lost and what remains. Use neither a farewell nor an appeal to stay. | Leaving can lose unsent text; list removal leaves the folder intact (UX-I6, UX-I15). |

The failure posture was confirmed by the stand-in, not the owner (`trail/content/cycle-1.md` § 2.3). The maps must not change the order, controls or focus behavior defined by the UXD.

## Grammar and mechanics

- Authored labels, headings and status words must use sentence case. Preserve the spelling of product names, role names and names supplied by a project.
- One exception, to the rule above and to the rule that names must remain faithful to their source: a step's name on a stone of the project screen takes a plain form, each hyphen a space and a capital on every word ("Spec Review", "Code Integrity"), and a running audit names which audit it is ("Design Audit"). Every other authored label keeps sentence case, every other name stays as given, and so does every step name outside the scene.
- Instructions must use an action verb. State descriptions must use the present tense; a completed event must use the past tense.
- Control labels and standalone status labels must have no final period. Body sentences must have final punctuation.
- An action that opens a folder chooser must end with `…`. Do not use an ellipsis to mean unknown progress.
- Use contractions in authored body text. Never put an abbreviation such as `can't` into a quoted name or returned reason that does not contain it.
- An authored explanation must put one idea in each sentence. Use at most two sentences before any returned reason, path or list of missing items.
- A limit on explanation length must never truncate the question, reached-when statement, finish line, server reason or owner's answer. Those are source text, not explanations to rewrite (`UXD.md` UX-F1, UX-F3, UX-F6).
- Counts must use digits, including zero and one. Use the matching singular or plural: `1 seed`, `2 seeds`; `1 item waiting on you`, `2 items waiting on you`.
- Progress must name its unit: `step 6 of 11`, `0 of 5 stations`. Do not convert a count into a percentage or an estimate.
- Relative event times must use `just now` below one minute, then completed whole minutes, hours or days: `4 min ago`, `2 hr ago`, `3 days ago`.
- Never round a relative age upward. For an old reading, keep its last-read time distinct from a run's start time (`UXD.md` UX-I8, UX-I9).
- An item-update mark's age must mean time since ka-desk first showed that marked difference in this project view. Keep it distinct from the underlying event's time, the latest reading and a run's start; qualify it as when the update was first shown wherever a bare age would imply when the event happened (`trail/content/cycle-2.md` § 3.2, stand-in's answer, not the owner's).
- When an absolute time is needed, use an unambiguous English month, day, year and 24-hour time, such as `5 Dec 2026, 14:05`. Include the time zone when the value is not local.
- A missing time must never become `just now`. Say that the time is not available if the state needs a time and the server gives none.
- A middle dot may separate short independent facts, such as a state and its age. Do not use a slash to join competing state words.
- When something waits and a walk runs, the header and the window title say both, in one order: `<n> waiting on you` first, then `Walk running`, such as `1 waiting on you · Walk running`. Never put `Walk running` first, and never let it stand alone while a count of what waits is given and above zero (`UXD.md` UX-S2, UX-I17; owner's answer, `trail/content/cycle-4.md` § 3.3).
- How long a run has gone is a length, not an age. Say it in whole minutes, hours or days rounded down, and never with `ago`. Count it from the run's start as the server gives it, never from the last reading. When the server gives no start, say the time is not available, as the rules on age and on a missing time above require (`UXD.md` UX-F2 step 3; RN-18).
- Authored text must spell out an unfamiliar acronym at first explanatory use. `PRD` means product requirements document; compact later action labels may use `PRD`.
- Role names must use the name the server gives. A running step with no role must name the step and its place, without deriving a role (`UXD.md` UX-F2, UX-I1).
- Currency and price copy is outside the product's scope; do not add it. Counts and elapsed time need no financial or physical-unit conventions (`PRD.md` § Out of Scope).

The time format and explanation limit were confirmed by the stand-in, not the owner (`trail/content/cycle-1.md` § 2.1). They must not be used to rewrite text quoted from another source.

## Terminology

The six journey terms below retain the PRD's meanings (`PRD.md` opening vocabulary table). An instance is a KensaiApp folder containing projects; a journey is the project's recorded progress through these terms.

| Concept | The term | Rejected, and why | Notes |
|---|---|---|---|
| An idea for the project | seed | task, ticket: confuse an idea with a unit of execution | Use `Seeds not yet picked` for the candidate list. |
| A bounded goal within a seed | station | milestone, phase: introduce a second name | Use `open` for the current station. |
| A unit carried from specification to merged code | change | task, run: confuse work with its execution | A change may have several steps. |
| A run carrying changes until a station is reached | walk | workflow, pipeline: lose the product's name | Do not call every launcher a walk. One exception, in the header and the window title only: `Walk running` says a walk runs whichever walk it is, including the one that writes the product documents. That use names no launcher, step or role, and it never grants the walk a line, a time or a stop. Those belong to the change's own walk (RN-14). |
| The project's statement of done | finish line | goal, milestone: collide with station | Preserve its statement as given. |
| The record of finished work | trail | history, archive: introduce synonyms | `Walked so far` is the established heading, not a second object. |
| The owner's decision is needed | waiting on you | pending, blocked: do not say who must act | Covers the kinds in `UXD.md` UX-I12. |
| A seed not selected for work | not yet picked | waiting: collides with waiting on the owner | Confirmed by the stand-in, not the owner (`trail/content/cycle-1.md` § 2.4). |
| No owner item waits and no walk runs | resting | idle, all clear: add competing state labels | Never claim rest from incomplete information (UX-I17). |
| A capability gives no information yet | cannot be shown yet | empty, none: claim an observed absence | Name the missing kind or part (UX-I10). |
| A retained earlier reading | old | live, current: imply a fresh reading | Name when it was read (UX-I9). |
| A walk with no live run according to KensaiApp's check | gone | crashed, killed: invent a cause | Attribute the check to KensaiApp (UX-F8). |
| A listed instance whose folder is gone or no longer an instance | missing | deleted: asserts an unestablished cause | List removal is distinct from deleting files (UX-S9). |
| The program providing journey readings and moves | KensaiApp's journey server | backend, daemon: expose implementation vocabulary | Explain on first use as the program ka-desk reads the journey from. |
| Starting and stopping work | start, stop | launch, kill: add needless synonyms | Launcher controls name their own work (UX-I1). Each of the five launchers has a start. A stop is offered only for the change's own walk, named for its launcher: `Stop the walk`, or `Stop the change` when the change launcher carries it. Write no stop for any other running walk (RN-15). |
| Removing a change from work | drop | delete: implies erasing its record | The confirmation must name the change and reason (UX-I4). |
| Removing a saved instance entry | remove from the list | delete instance: suggests changing its folder | Say the folder is not touched (UX-I15). |
| The names at the top that say where the owner is: KensaiApp, then the instance, then the project | where you are, as the name given to screen readers; documents say the path at the top | path, trail, breadcrumbs: `path` already means a file's location (`Copy path`) and `trail` means the record of finished work | Never write `path` or `trail` for it in authored text. Each name in it keeps its own name as given (RN-13). |
| An answer transmitted to its role | sent | accepted, resolved: promise a later state | `Taken` requires the disk's evidence (UX-S3a). |
| Work already recorded as finished | done | successful: may suggest more than completion | Do not relabel a dropped change as done. Also names a kept step the walk went on past (§ Item updates, *A kept step*). |
| An item newly shown after an earlier reading | new | created: claims when the underlying item came into being | Does not describe a first reading or an unavailable reading alone. |
| An observed difference in an item already shown, including the header's state | updated | changed: collides with the unit of work called a change | Does not describe an unchanged reading. |
| Information shown before that is no longer supplied | no longer given | deleted, completed: infer an outcome the reading does not establish | Name only the observed withdrawal of information. Covers a withdrawal with no step taking its place; where a later step takes it, § Item updates, *A kept step*, applies. |

The three item-update terms follow the stand-in's answer, not the owner's (`trail/content/cycle-2.md` § 3.1); the unit of work remains **change**.

For the owner's launchers, name the work rather than the executable: **walk**, **change**, **owed moves**, **writing the product documents**, or **writing the PRD and the finish line** (`UXD.md` UX-I1).
Owed moves means the moves a review of the route left to do (UXD RN-25). Keep that explanation available in the action's supporting text; do not add another short name.

**Banned in anything a person sees:** the following exclusions bind text authored by ka-desk. Names, file paths, quoted questions and returned reasons must remain faithful to their source, with the one exception for a step's name on a stone of the project screen (*Grammar and mechanics*).

| Never | Say instead | Why |
|---|---|---|
| The journey model's Japanese names in authored interface text | seed, station, change, walk, finish line, trail | The PRD fixes the surface vocabulary. |
| user, end user as direct address | you | The reader is the owner, not a case description. |
| invalid, illegal as judgments of the owner's answer | what is missing or what the role refused | Name the condition rather than judge the person. |
| null, payload, endpoint, exception as an authored explanation | the named information or action that could not be read or completed | Internal terms do not tell the owner what to do. |
| 5 seeds waiting | 5 seeds not yet picked | Candidate seeds are not owner decisions waiting for answers. |
| Success!, All clear, Everything is up to date | the particular observed outcome | A local outcome cannot establish a global guarantee. |
| Read the report for a path-copy action | Copy path | Copying is not opening a document (UX-I5). |

Do not silently edit a returned question or reason to satisfy the banned-word table. Put any necessary plain explanation outside the quotation, and never add a cause absent from the source.

## Message patterns

The patterns below govern recurring states. Examples are illustrative wording, using UXD states; they are not a catalogue of strings to implement.
Use placeholders only for values established by the relevant reading. A missing value must use the relevant unavailable-information pattern instead of leaving a hole.

### Error

**Formula:** affected object or action + observed failure; known reason, if supplied; available recovery or the condition that restores the action.
If the failure concerns entered text, identify the field. If no fix is known, do not invent one or offer a retry the UXD does not provide.

**Examples:**

- Server unreachable: `ka-desk can't reach KensaiApp's journey server. Moves return when KensaiApp answers again.` Keep the last reading's age alongside it (`UXD.md` UX-F9).
- Folder rejected: `This folder isn't a KensaiApp instance. Choose an instance folder.` Keep the server's actual reason with the message rather than replace it with a guessed diagnosis (UX-F6).
- Answer refused: `The <role> refused your answer.` Show the returned reason, then identify the kept answer and the available send-again action (UX-S3a).
- Saved list unreadable: `ka-desk couldn't read its saved list of instances, so it started fresh.` Identify where the old file was set aside, with its path (UX-S13).

- Instance screen, server unreachable: keep the last reading, marked old. With none, say the projects cannot be shown because the journey server cannot be reached (`UXD.md` UX-S15). Every name at the top still works, so write no line withdrawing them (UX-I23).

Do not use a full failure message for information a server version simply does not provide. That is Partial, below.

### Empty

**Formula:** named object + observed absence; one available next action where the UXD provides one.
Do not infer an empty result from an unread or unavailable result. Do not add a synthetic empty-state message to the hidden waiting part of a resting project (UX-S3).

**Examples:**

- `No seed is picked.` The available next action may ask the PM to pick (`UXD.md` UX-S5, UX-F4).
- `No station is open.` Do not imply that one is opening unless the server reports its run (UX-S5).
- `No names match your search.` Apply only to the searched list, without claiming the project has no entries (UX-S8).
- `Nothing has been walked yet.` Apply only to the trail (UX-S7).
- On the instance screen, say in place of the stones and the panel's lines that the instance has no projects, naming the instance (`UXD.md` UX-S15). Never say a project is resting on that screen.
- `No walk is running.` Write it on the instance screen only where the reading says no walk of that project runs. Never write it, or `No seed is picked`, for something that could not be read (Partial, below).

### Loading

**Formula:** present-progress verb + named object or recipient. Do not claim completion or supply a percentage without one given by the source.

**Examples:**

- `Reading the journey` for a project's first reading (`UXD.md` UX-S1).
- `Checking KensaiApp's folder` while checking the chosen folder (UX-S11).
- `Sending to the <role>` while transmitting an answer; never `Answer taken` at this stage (UX-S3a).
- For the first reading of an instance's projects, say its projects are being read, naming the instance (UX-S15).

A later reading must not replace the last reading with first-load wording (UX-S1). Use the old-reading rule when the server becomes unreachable.

### Partial

**Formula:** state the available result; name each unavailable part and its limit. Use a qualification wherever an unqualified absence would claim more than the reading establishes.

**Examples:**

- `Nothing waits on you that ka-desk can show.` Follow with the names of the waiting kinds that cannot be shown yet (`UXD.md` UX-S3).
- `The finish line can't be shown yet.` Keep available station and change information readable, without claiming there is no finish line (UX-S5).
- `Old · read 4 min ago` on retained information after a lost connection. Keep the connection explanation separate from the retained state (UX-I9).

- On the instance screen, when the server cannot list the instance's projects yet, say they cannot be listed yet and that a project is opened from the project list, with `Open the project list` as the control. Draw no stone, and write no statement that there are no projects (UX-S15).
- On the instance screen, when a project's seed cannot be read, its stone and line say so. When whether its walk runs cannot be read, its line says so. Neither reads `No seed is picked` or `No walk is running`, because neither absence was observed (UX-F10, UX-S15).
- On the instance screen, the line at the top of the panel says that what waits on the owner shows on each project's own view. It says where to look and never that nothing waits, and nothing on the screen implies all clear or rest (UX-S15; RN-16).

The header count must count given waiting items only, while missing-kind lines must identify the unavailable kinds in the waiting part (UX-I17).
Never count those explanation lines as waiting items. Never say `Resting` while any waiting kind is unavailable (UX-I17).

### Recovered

**Formula:** name what is available again; state the resumed action only when the reading establishes it. Do not repeat the error, apologize or declare unrelated work successful.

**Examples:**

- `Reading again` when the journey server answers after a connection loss (`UXD.md` UX-F9).
- `Stopped questions can be shown now` when that waiting kind becomes available; show the items or qualified absence the reading supports (UX-S3, UX-I8).

An answer becoming taken is an outcome, not a connection recovery. Use the answer progression below.

### Item updates

**Formula:** observed difference (`New`, `Updated`, or information no longer given) + the mark's age, qualified where needed as when ka-desk first showed that difference.
The mark identifies its item, including the header's state; keep its words beside that item under `UXD.md` UX-I8. The pattern changes no action, mark lifetime, focus behavior or announcement rule.

- Use `New` only for an item newly shown after an earlier reading, and `Updated` only for an observed difference in an item already shown. Neither says when an underlying item was created or an event occurred (`trail/content/cycle-2.md` § 3.1, stand-in's answer, not the owner's).
- When previously supplied information is no longer given, say only that. Never infer deletion, completion or a cause from that withdrawal alone (the same answer, § 3.1). The one narrow exception is *A kept step*, below.
- A first reading establishes a baseline. An unavailable reading alone is not a new item or an update; retained information follows Partial's old-reading rule. An unchanged reading must not be described as a fresh update (the same answer, § 3.1).
- Apply Grammar and mechanics' mark-age meaning to new items, updated items, the header and information no longer given. Recovery may reveal an older event for the first time: never say that event happened just now. Missing time must not become `just now` (the same answer, § 3.2).

**Examples:**

- The corpus's `New · <age>` describes an item newly shown after an earlier reading; it does not mean newly created. Where the age could be mistaken for creation time, an illustrative form is `New · first shown 2 min ago` (`UXD.md` UX-I8; stand-in's answer in `trail/content/cycle-2.md` §§ 3.1–3.2).
- The corpus's `Updated · <age>` covers an observed difference in an existing item or the header. Where event time could be inferred, an illustrative form is `Update first shown 4 min ago`, never `Changed on disk 4 min ago` (the same answers).
- The corpus's `Something shown here before is no longer given · <age>` claims only the missing information. Where the age needs clarification, an illustrative form is `Something shown here before is no longer given · update first shown 2 min ago`, never `Deleted 2 min ago` (the same answers).

These examples pressure-test the wording rule; they do not prescribe replacements for the corpus's strings. The source of a mark's age and the observed-difference limit apply to every use of this pattern.

On the instance screen, a picked seed, or a walk that starts or stops, is marked beside the project's line with the same terms and the same age meaning. The mark names its project, so it is understood without the stone (`UXD.md` UX-F10 step 7).

**A kept step.** A running change's earlier steps keep a word beside their stone (`UXD.md` UX-F2 step 3, UX-A12). The journey server gives only the steps a walk waits on now, so ka-desk calls a step `done` only on this evidence (`trail/content/cycle-3.md` § 3.1, stand-in's answer, not the owner's; reasoning in `trail/content/self_answer-3.md`):

- ka-desk received an answer, since this project was opened, that gave the step as running.
- A later answer for the same change gives a step that was not given beside it, and gives no entry for the first step.
- `done` claims only that the walk went on past the step, because a step that halts launches nothing after it. Never say passed, approved, succeeded, merged, or when the step ended. Any age on it counts from when ka-desk first showed the step as done (§ Grammar and mechanics).
- An old reading kept after the server is lost never turns a step done.

When a later answer gives less, the step is not called done:

- The walk halted or ended and no step takes its place: say only that the information is no longer given.
- The step is given again: call it running.
- One of several parallel runs of the step leaves while another is still given: the step stays running.
- A step from before the project was opened, or still to come, gets no word. ka-desk claims nothing it was not given.

Named limit: this rule never calls the last step of a change done, because no later step is given after it. The change's end reaches the trail through another reading.

**Requests, outcomes and confirmations:**

- A role-owned request must say who was asked and what they were asked to do. An outcome must name that role only when established by the reading (`UXD.md` UX-I1, UX-I2).
- A launcher acknowledgment must use the owner's voice only after a press in the current ka-desk session. `You started the walk` acknowledges the request; it must not replace the separate observed running state (UX-I1).
- An acknowledgment must remain distinguishable from a result through wording about the requested action and the separate server-read state. Never add `now running` to a press acknowledgment (UX-I2).
- A launcher observed elsewhere or after restarting ka-desk must have no attributed initiator. Use a state such as `Walk running`, not `You started the walk` (UX-I3).
- An answer must progress through sending, sent to the role, then taken by the role. Never merge those claims into one `Done` label (UX-S3a).
- A run ending without the move must say both facts: the run ended, and the journey does not show the move made. Never invent why it ended (UX-I2).
- A gone walk must identify KensaiApp's observation that no live run was found. Do not call it a crash or say work was lost (UX-F8).
- The one stop ka-desk offers is for the change's own walk. Its confirmation names that walk or change, in the words of the Terminology row for start and stop. Write no stop, no line and no role for any other running walk; the header's `Walk running` is all it says of one (`UXD.md` UX-I1, UX-I4; RN-15).
- A confirmation must name the action and what ends or is lost. Both choices must name their consequences, such as `Stop the walk now` and `Keep it running`, rather than `Yes` and `No` (UX-I4).
- Removing an instance must say that only the list entry and its chosen KensaiApp folder setting are forgotten. It must not suggest deleting the folder (UX-I15).
- An answer or reason kept after a refusal or connection loss must be described as kept for this session. Never promise that unsent text survives quitting (UX-I6).
- A disappearing confirmation must name the observed reason or unavailable connection. Do not leave an unexplained closed state (UX-I22).
- A copy acknowledgment must name the copied object when read alone. A visible `Copied` may have the accessible name `Path copied` (UX-I5, UX-A9).

## Accessibility of text

These are text obligations within the UXD's WCAG 2.2 Level AA bar (`UXD.md` UX-A1, UX-A3, UX-A9, UX-A10, UX-A12).
WCAG means Web Content Accessibility Guidelines. Do not treat this section as a claim that the implemented app has passed them.

- Every state carried by colour or motion must also have words saying the same thing. Those words must remain after the effect ends, including old, missing, open, running and waiting states. One carve-out, the owner's: a step's state on a stone is carried by colour and by the ball, and the ball stays when motion is stopped. Its words, done, running, waiting on you or not reached, are said to screen readers with each step's name in the chain's order, and are not drawn. A change of step while motion is stopped is told by a short word beside the change in flight that names the step (`UXD.md` UX-A3, UX-A12, UX-I8; RN-17).
- The names at the top that say where the owner is must have an accessible name that says so in plain words and contains neither `path` nor `trail`. Each name is a control, and the last one is the owner's place, which it says to screen readers. A control whose visible name does not say where it leads takes its destination after the visible name, such as `KensaiApp, the project list` (`UXD.md` UX-I23; RN-13).
- Every screen title must say which screen is open. A project title must include the project name and the same qualified state as the header (UX-I18).
- Every heading must name what its part contains. Every input must have a visible label naming what to enter; a placeholder is not that label.
- A control's accessible name must contain its visible label. When several controls share a label, add the relevant object, such as `Copy path for <entry name>`, without changing the visible words' order.
- Keep role, state and pressed-state information available to assistive technology without treating those as extra visible-label words to repeat.
- A link must name its destination or purpose when read alone. Never author `here`, `more` or a bare arrow as its only name.
- A repository link required by the UXD must keep the full address visible and copyable (UX-I20). Do not replace it with an unexplained `Get started` link.
- An error must name the affected input in text. Keep its known correction associated with that input; never rely on colour to identify it.
- For an informative image, write an alternative stating its information or function. Decorative images must have an empty alternative; the duplicate journey scene must add no spoken narration (UX-A12).
- Status announcements must name the object and outcome so they make sense without sight of the panel. Announce only the event classes listed in UX-A9; do not narrate every clock tick or running-step update.
- If focus already reads a replacement line after a confirmation closes, do not add a second announcement of that same closing (UX-A9).
- Authored prose must use ordinary English a first-time reader can understand without looking up words. Define necessary product terms at first explanatory use; keep exact paths and quoted source text unchanged.
- Instructions must name a control or object, not its colour, direction or motion. Use `Choose the project`, not `Click the blue item on the left`.
- Do not shorten a meaningful label, question or error to preserve a layout. Ask for the text to wrap or reflow; visual measurements remain `DESIGN.md`'s.

## Localization

ka-desk's interface must use English (`PRD.md` § UX Notes, Language). Do not add a language picker or write translated interface copy under this standard.
The source-language rules below were confirmed by the stand-in, not the owner (`trail/content/cycle-1.md` § 2.5). They do not extend the product to another language.

- Author a whole message rather than sentences assembled from independently translated pieces. Keep singular and plural forms as whole messages, with matching verb agreement.
- Examples may use descriptive named placeholders such as `<project name>`, `<role>` and `<last-read time>`. Do not use unexplained numbered placeholders in a writing handoff.
- Only interpolate the value the placeholder names. Do not embed an action, punctuation or a sentence fragment in a value intended as a name.
- Names, paths, server reasons and owner-entered text must remain as given. Do not change their spelling, punctuation or language to make an English sentence agree.
- Put a name in its own clause or labelled value when wrapping it in possessive English would alter it. Do not infer a person's gender from a name or role.
- A writing handoff must identify the state, who is addressed, each placeholder's meaning, and whether an example is illustrative or required by an upstream rule.
- Do not impose a new numeric expansion allowance. The words must remain whole when text enlarges or wraps; the UXD's reflow bar and `DESIGN.md` govern available space.
- Product names such as ka-desk and KensaiApp, file paths and identifiers must not be translated. Approved legal language must remain exact; a conflict must be raised rather than edited here.

## Traceability

Each row covers the text-bearing states of its UXD screen. The rule applies to every occurrence of that state, including setup and layers.

| UXD state or requirement | Covered by | Notes |
|---|---|---|
| UX-S1 project view: no journey, first read, unreachable, read | Empty, Loading, Error, Partial; Voice | No journey is distinct from no reading. |
| UX-S2 header: identity, state, old reading | Terminology; Partial; Grammar and mechanics | Never use resting for incomplete waiting information. |
| UX-S3 waiting: none, first read, missing kinds, old, items present | Empty, Loading, Partial; Tone | Resting suppresses the panel; partial does not. |
| UX-S3a answer: empty, sending, refused, elsewhere, sent, taken | Tone; Error; Requests, outcomes and confirmations | Labels name the answer and receiving role. |
| UX-S4 running or next move: none, first read, old, running | Empty, Loading, Partial; request and attribution rules | No inferred initiator or running role. |
| UX-S5 station, change, seed, finish: absent, first read, unavailable, present | Empty, Loading, Partial; Terminology | Preserve reached-when and finish text. |
| UX-S6 seeds: none, first read, unavailable, list | Empty, Loading, Partial; not-yet-picked terminology | Candidate seeds must not read as owner questions. |
| UX-S7 trail: none, first read, old, counts | Empty, Loading, Partial; counts and units | Counts must name the kind. |
| UX-S8 full list: no matches, old, matches | Empty, Partial; accessible control names | No matches describes only the search. |
| UX-S9 project list: reading, unavailable, missing, current project | Loading, Partial; missing and removal terminology | Identify the affected instance. |
| UX-S10 first use: none, checking, rejected, unreadable setting | Tone; Empty, Loading, Error | Explain the chosen instance folder. |
| UX-S11 KensaiApp folder: checking, unsuitable, missing, found | Loading, Error; Recovered where applicable | Preserve supplied reason; no guessed cause. |
| UX-S12 missing tools: checking, missing list | Loading, Error; link rules | Name each missing tool; promise no installation. |
| UX-S13 saved list unreadable | Error; paths and source-text rules | Name the set-aside file's path. |
| UX-S14 scene: no journey/read, old, populated | Terminology; Accessibility of text | No unique information or duplicate spoken text. |
| UX-F1–UX-F9 | Tone; all five patterns; outcome rules | Covers answering, watching, acting, switching, setup, searching, gone walks and connection recovery. |
| UX-I1–UX-I3 | Requests, outcomes and confirmations; attribution rules | Press, run and recorded result remain separate claims. |
| UX-I4–UX-I6 | Confirmation and copy rules; Tone | Name what stops or is lost; session-only retention. |
| UX-I7–UX-I10 | Accessibility of text; Partial; Recovered | Words survive effects; absence requires a complete reading. |
| UX-I8 item updates, including the header and information no longer given | Item updates; Grammar and mechanics; new/updated terminology | Ages name first display of an observed difference, never an inferred disk-event time. |
| UX-F2 step 3 and UX-A12 a finished step's word | Item updates, *A kept step*; Terminology (`done`, `no longer given`) | `done` claims only that the walk went on past the step. |
| UX-I11–UX-I14 | Tone; Partial; accessible announcements | No new message or focus behavior is introduced. |
| UX-I15–UX-I18 | Removal rules; Terminology; screen-title rules | Includes pause/reduced-motion words and qualified header state. |
| UX-F10, UX-S15 the instance screen | Empty, Loading, Error, Partial; Item updates; Terminology | Nothing on it claims rest, all clear, no seed or no walk for what could not be read. |
| UX-I23 the names at the top | Terminology; Accessibility of text | Each is a control; KensaiApp and the instance lead somewhere. |
| UX-S2 and UX-I17 both header states; UX-I1 the one stop | Grammar and mechanics; Terminology; Requests, outcomes and confirmations | Waiting first, then `Walk running`; a stop only for the change's own walk. |
| UX-I19–UX-I22 | Voice; accessible links; replacement-line rules | No effect-wait message, no network notice, no unexplained confirmation closing. |
| UX-A1–UX-A13 | Accessibility of text; source-text preservation | Text obligations only; visual values and operation remain the UXD's and DESIGN's. |

## CONTENT Review Notes

- **RN-1 — Evidence and examples.** Checked 2026-12-05: `rg --files products/ka-desk` listed product documents only; no running interface string files were found.
  The three approved reference screens supply `Ask the PM to pick`, `Stop the walk`, `Nothing waits on you` and `Open the trail`.
  They are under `docs/proposals/2026-11-19_kensaiapp-management-app/material/reference/`.
  Examples beyond those references and the UXD are proposed test sentences, so this document must not describe them as shipped copy.
- **RN-2 — Voice and register.** The observable-state rule follows `PRD.md` §§ Goals and Success Metrics; the direct address and no-celebration register are this seat's choices.
  The stand-in, not the owner, confirmed those choices, the failure posture, the explanation limit and time conventions (`trail/content/cycle-1.md` §§ 2.1–2.3).
- **RN-3 — One waiting meaning.** The approved running and waiting references say `5 seeds waiting`; the resting reference says `5 seeds · none picked`.
  `UXD.md` § Open Questions sends this collision to the verbal language. Use `not yet picked` for candidates because waiting on you names an owner action.
  The stand-in, not the owner, confirmed this term (`trail/content/cycle-1.md` § 2.4). This changes words, not the scene or the product's definition of a seed.
- **RN-4 — Text without effects.** States must remain readable after motion ends (`UXD.md` UX-I8, UX-A3).
  The rules require lasting state words without adding a separate notice to every update.
- **RN-5 — Upstream authorship.** The resting exception is the owner's decision carried in `PRD.md` version 7 and `UXD.md` RN-27.
  The partial-waiting additions come from a stand-in, not the owner, as `UXD.md` RN-28 and `trail/uxd/cycle-3.md` § 2.10 explicitly state.
  This document follows that UXD without relabelling the stand-in's answer as owner-confirmed.
- **RN-6 — No visual rule is derived here.** `DESIGN.md` § Layout permits wrapping and has no fixed height on questions, answers, reached-when text or errors.
  Therefore the short explanations need not truncate source text. The water and motion questions in `DESIGN_open_issues.md` do not decide wording.
- **RN-7 — English with whole messages.** English-only is fixed by `PRD.md` § UX Notes.
  Whole messages and descriptive placeholders preserve agreement and meaning when values change, without promising translated releases.
  The stand-in, not the owner, confirmed these source-language rules (`trail/content/cycle-1.md` § 2.5).
- **RN-8 — Sibling checks.** `SRS.md` FR-42–FR-49 agree with the launcher attribution used here.
  `fdr.md` R-40, R-42 and R-91 retain the earlier all-role wording; `fdr_open_issues.md` § 1.1 owns that reconciliation.
  This document derives the current rule from the PRD and UXD, and must not silently revise the FDR.
- **RN-9 — Attribution.** The voice behavior chart, adjacent-trait boundaries, tone maps and corpus test draw on `peterbamuhigire/design-system-skills`, the voice-tone-and-content-style-guide skill (MIT).
  That source credits Podmajersky's *Strategic Writing for UX* and Ben-David's *The Fundamentals of UX Writing*.
  The message formulas and text-accessibility lens draw on `mittuled/skill-os`, its content-design-spec skill (MIT).
- **RN-10 — Observed item updates.** The stand-in's answers, not the owner's, in `trail/content/cycle-2.md` §§ 3.1–3.2 authorize the item-update pattern, its three terms and its age meaning.
  The existing marks are `New · {age}`, `Updated · {age}` (also on the header), and `Something shown here before is no longer given · {age}` (`../crates/ka-desk-core/src/domain/words.rs:L275-L279`, checked 2026-12-14).
  A first drawing establishes a baseline; a lost connection does not advance it; unchanged words retain their stamp (`../crates/ka-desk-core/src/domain/change_marks.rs:L146-L166,L190-L215`; `../crates/ka-desk-core/src/domain/change_marks/compare.rs:L43-L49`, checked 2026-12-14).
  The age uses the drawing's supplied moment and the mark's first-shown stamp (`../crates/ka-desk-core/src/domain/change_marks.rs:L156-L166`; `../crates/ka-desk-core/src/domain/change_marks/place.rs:L66-L68`, checked 2026-12-14), so it cannot establish when an unseen disk event happened.
  These grounds require observation wording, including after recovery, without changing the calculation or the experience's mark lifetime (`UXD.md` UX-I8).
- **RN-11 — A kept step.** The stand-in's answer, not the owner's, in `trail/content/cycle-3.md` § 3.1 resolves a clash between `UXD.md` UX-F2 step 3, which gives each step a state word `done` among them, and this document's earlier bar on inferring completion from a withdrawal.
  The word is kept for what ka-desk can know: it saw the step running, and a later answer for the same change gives another step and none for the first. A halted step launches nothing after it (`step_outcome_contract.md` § The halts in the shared core), so the walk went on; no outcome follows from that, so none is claimed.
  The journey server gives only the steps a walk waits on now (its `read_change_step` description), which is why no other evidence is available. `running_stones` draws only the steps of the answer held now (`../crates/ka-desk-core/src/domain/scene.rs:L29-L36`, checked 2026-12-25). Whether the stone stays blue and how it looks are the experience's and `DESIGN.md`'s, not decided here.
- **RN-12 — A step's name on a stone.** The owner, trying the app on 2026-12-30, said: "Let's make the names "not technical". Capitalize, remove hyphens." and "Example Spec Review , Not Spec review". A step's name on a stone is read by a person looking at the scene, not copied into a command, so the plain form serves them where the given form does not. The exception reaches only that name on that screen: the panels, the paths and every other name keep the name as given, and every other authored label keeps sentence case.
- **RN-13 — The names at the top.** The owner asked for them and chose that KensaiApp opens the existing list of instances and projects until a main screen takes its place (`trail/content/cycle-4.md` § 3.2, owner's answer). The documents call the whole the path at the top, which collides with a file's path (`Copy path`) and with the trail of finished work, so the name given to screen readers is a plain statement of where the owner is. The rule is checkable on one string: the accessible name says where the owner is and holds neither word. The destination-after-name rule applies the existing rule that an accessible name contains its visible label.
- **RN-14 — `Walk running` for any walk.** The owner chose that the header says both when something waits and a walk runs, and that it says a walk runs whichever walk it is (`trail/content/cycle-4.md` §§ 3.3 and 3.4, owner's answers). The terminology row still bars calling every launcher a walk, so the exception is written narrow: the header and window title only, with no launcher, step, role or stop attached. Whether `walk` is the right word for the writing of the product documents is a question of meaning, which is the PRD's. This document follows its ruling and changes no meaning.
- **RN-15 — One stop.** The owner chose that ka-desk stops only the change's own walk (`trail/content/cycle-4.md` § 3.5, owner's answer; `trail/prd/cycle-11.md` § 2.1). The words for starting each launcher stay. The earlier stop wording for the change launcher stays, narrowed to the case where it carries the change in flight. A control that no longer exists gets no words.
- **RN-16 — The instance screen's words.** `trail/content/cycle-4.md` § 3.1 (owner's answers) fixes a screen of stones with their seeds, a panel of the same projects in words, no on-call, and no waiting questions until the journey server can report them. The rules written for it keep three claims true: an absence is written only where it was observed, a project is never called resting, and the line about what waits says where it shows and never that nothing waits. The PRD's own words, `No seed is picked`, `Walk running` and `No walk is running`, are carried as given. The corpus does not hold the screen's strings yet, so the examples are proposed wording, not shipped copy.
- **RN-17 — The stone's state in words.** The owner chose that a stone shows done and running by colour and by the ball, with the words said to screen readers and not drawn (`trail/content/cycle-4.md` § 3.5, owner's answer). That narrows this document's own bar that state words stay drawn after an effect ends, so the carve-out is written into that rule and stated as the owner's. A step's name said to screen readers keeps the name as given, because RN-12's plain form is for the name drawn on a stone only.
- **RN-18 — A run's length.** The UXD adds how long the run has gone beside the change's name (`UXD.md` UX-F2 step 3). No format was given, so the rule only applies the existing rounding, missing-time and last-reading rules to it, and adds that it is never written as an age.
