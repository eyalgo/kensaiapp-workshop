# NFDR — tracker18

**Status:** Settled
**Owner:** Principal Architect
**Version:** 29 — the twenty-fifth companion's two items folded in, and the companion removed (`products/tracker18/docs/trail/architecture/cycle-25.md` §§ 2.1 and 3.1; the reasoning is `products/tracker18/docs/trail/architecture/self_answer-36.md` §§ 2.1 and 3.1). A `companion-self-answer` run raised item 2.1 and the PM raised item 3.1 from downstream, both on 2026-11-24, and a stand-in answered both in the owner's seat, not the owner. QC-82 now says a browser whose start press does not reach the button it was aimed at has not started, in CONTENT's words, and § 9's *pointer press* bullet heading and QC-82's trace say the press was delivered to the point it was aimed at rather than to the page. QC-64 is restated, with one sentence saying it reaches only the contracts `application/contracts.py` states. QC-90 is new: the harness's unit tests stand in for a Selenium or Playwright object only with a checked mock built from the pinned library's own class, so the two adapters' unit tests may import their own library and no other module outside `tests/e2e/` may. The harness does not meet QC-90 yet. § 10 gains QC-90's row. No record moves. Nothing is left unresolved, so this document stays Settled (RN-38). At 28: the twenty-fourth companion's one item folded in, and the companion removed (`products/tracker18/docs/trail/architecture/cycle-24.md` § 3.1; the reasoning is `products/tracker18/docs/trail/architecture/self_answer-35.md` § 3.1). The Architect raised it from downstream on 2026-11-24, and a stand-in answered it in the owner's seat, not the owner. QC-82 stands, and the number of launches stays on the leg's line. QC-82 now says which line that is: a started browser's release line, which prints the count every time, 1 included; for a browser whose start press missed on every launch, its failure line; and no line at all for a browser that failed before any launch. Its harness test reads the count from those two lines only, and § 10's QC-82 row follows. CONTENT version 5 gives the release line its place for the count, so the two documents agree. No record moves. Nothing is left unresolved, so this document stays Settled (RN-37). At 27: the twenty-third companion's two items folded in, and the companion removed (`products/tracker18/docs/trail/architecture/cycle-23.md` §§ 3.1 and 3.2; the reasoning is `products/tracker18/docs/trail/architecture/self_answer-34.md` §§ 3.1 and 3.2). The PM raised both from downstream on 2026-11-23, and a stand-in answered both in the owner's seat, not the owner. The pinned WebKit build's mouse presses missed their target on some runs: QC-89 is new, every leg clicks with its own library's pointer press and nothing stands in for it; QC-82 is restated, a browser whose pointer press does not reach the page has not started, the start press runs in every leg, a relaunch has a fixed limit the leg's line prints, and no test is run again; § 9 gains the dependence ADR-0009's *Dependence* does not name, with its dated readings. § 9 also says, in SRS § 8's words, that a test that drives a browser runs once in each leg and a test that drives no browser runs once. No record moves: ADR-0009 is Accepted and none of its decisions changes, and the next record that supersedes it carries the dependence, QC-89 and the count. § 9's *no layer 1 to 4* bullet now names the WebKit adapter, and § 10 gains QC-89's row and restates QC-82's. Nothing is left unresolved, so this document stays Settled (RN-36). At 26: the twenty-second companion's one item folded in, and the companion removed (`products/tracker18/docs/trail/architecture/cycle-22.md` § 3.1). The PM raised it from downstream on 2026-11-23, with the owner's ruling of that day, "Use WebKit.", as the PM recorded it in the answer slot. The end-to-end layer's third leg is headless WebKit through Playwright, from the build the pinned release bundles, on every machine the suite runs on, in place of the released Safari on a Mac. ADR-0009 records it and supersedes ADR-0008, whose Chrome and Firefox legs it carries unchanged. B-4, QC-39, QC-40, QC-74, QC-76, QC-82 and QC-84 are restated. QC-79, QC-80, QC-86, QC-87 and QC-88 now trace to ADR-0009. The carry rule, § 9's layer-5 row and three of its bullets, and § 10's preamble and QC-82's row follow. The Safari readings in § 9 stay as the record of those runs. Nothing is left unresolved, so this document stays Settled (RN-35). At 25: the twenty-first companion's one item folded in, and the companion removed (`products/tracker18/docs/trail/architecture/cycle-21.md` § 3.1; the reasoning is `products/tracker18/docs/trail/architecture/self_answer-32.md` § 3.1). The PM raised it from downstream: two § 9 sentences said Safari's remote automation is off on the owner's Mac, and later on 2026-11-22 it was on. The answer confirmed the draft with three additions, and all are folded. § 9's *no layer 1 to 4* bullet keeps "Safari's leg under the gate is not measured", and its reason is now that nothing has run that leg under the gate tool since the setting was turned on. § 9's *Layer 5 reads the machine in two ways* bullet keeps the gate run as the record of that run, says its Safari failure was because the setting was off at the time, and adds the two later runs outside the gate tool that passed Safari's leg. Each reading of the setting is dated, never in the present tense. § 10's table and every record are unchanged. Nothing is left unresolved, so this document stays Settled (RN-34). At 24: the twentieth companion's four items folded in, and the companion removed (`products/tracker18/docs/trail/architecture/cycle-20.md` §§ 3.1 to 3.4; the reasoning is `products/tracker18/docs/trail/architecture/self_answer-31.md` §§ 3.1 to 3.4). The PM raised all four from downstream: `tests/e2e/` now holds a test, `test_the_first_page_opens`, and the project card's `Test command:` runs it, so four sentences that said otherwise had gone false. The answers confirmed each draft, three with additions, and all are folded. § 9's *no layer 1 to 4* bullet now gives the dated reading of 2026-11-22, Chrome and Firefox green under the gate and Safari's leg not measured, and says a `motion.js` parse error is not measured because neither the script nor QC-84's departing-mark test exists yet. § 9's *Layer 5 reads the machine in two ways* bullet now writes that run whole: Chrome and Firefox passed and named their releases, and Safari's leg failed, did not skip, and exited the run 1. § 10's opening now says the card runs `pytest tests/e2e/` in each browser the machine can drive, that a row is gated only as far as its layer-5 test exists, and that QC-80's row is the one the card's run does not gate. QC-80's *verified by* now rests its "never after it" on the card's end-to-end run being in the card already. RN-23, RN-24, RN-28 and RN-29 stay as history. § 10's table and every record are unchanged. Nothing is left unresolved, so this document stays Settled (RN-33). At 23: the nineteenth companion's one item folded in, and the companion removed (`products/tracker18/docs/trail/architecture/cycle-19.md` § 3.1; the reasoning is `products/tracker18/docs/trail/architecture/self_answer-30.md` § 3.1). The PM raised it from downstream: QC-48's *verified by* still said the layer-6 walk is written with a later change and that four tests in `tests/integration/test_timed_run.py` run the timed run, and that change has landed. The answer confirmed the draft with one addition, and both are folded. QC-48's sentence now names the walk, `tests/architecture/test_harness_timers.py`, says no test the suite runs calls the harness with no timer, and drops the four line numbers. § 10's QC-48 row names no module, as no § 10 row does. RN-28 and RN-31 were true when written and stay as history with no correction mark. No record moves. Nothing is left unresolved, so this document stays Settled (RN-32). At 22: the eighteenth companion's one item folded in, and the companion removed (`products/tracker18/docs/trail/architecture/cycle-18.md` § 3.1; the reasoning is `products/tracker18/docs/trail/architecture/self_answer-29.md` § 3.1). The PM raised it from downstream: QC-48's layer-6 clause said every harness function it names defaults its timer, and five of seventeen do. The answer confirmed the draft with two additions, and both are folded. QC-48's reason now says that some of those functions default `timer` and the rest take it with no default, so a call that hands in no timer either reads the machine's clock or fails, and it names no count. RN-28's *What the files say* bullet, which made the same claim, is marked corrected and left as history. The walk, its four call sites and § 10's row are unchanged. No record moves. Nothing is left unresolved, so this document stays Settled (RN-31). At 21: the seventeenth companion's one item folded in, and the companion removed (`products/tracker18/docs/trail/architecture/cycle-17.md` § 3.1; the reasoning is `products/tracker18/docs/trail/architecture/self_answer-28.md` § 3.1). The PM raised it from downstream: QC-1 did not place `images/`, which the product root now holds. The answer confirmed the draft with three additions, and each is folded. QC-1 now says the root may hold `images/`, the two image build definitions and the bash command that builds both, setup tooling for the end-to-end suite outside both units and no part of the tracker, as it says of `.behave/`. Its trace gains SDD § 3's units paragraph, which at version 7 places the folder the same way. Its *verified by* says why the root listing test needs no `images/` and names the test that holds the two build definitions, and it holds a stray file there as a review at `development-design`. § 9's *Outside the layers* bullet gains the shell packet's parse gate for `images/build.sh`, with no § 10 row. No record moves. Nothing is left unresolved, so this document stays Settled (RN-30). At 20: the two choices to confirm in the sixteenth companion folded in, and the companion removed (`products/tracker18/docs/trail/architecture/cycle-16.md` § 2.1, § 2.2; the reasoning behind both confirmations is `products/tracker18/docs/trail/architecture/self_answer-27.md`). Both were confirmed, each with one addition. QC-80's timing of the 1,000-slab board stays out of the suite as drafted, and its tail now says when the card's end-to-end run must leave that test out: in the change that writes the test, never after it, checked at `development-design`'s review of that change. QC-48's last sentence and § 9's fresh-clone bullet stay as drafted: a bound on how long a test waits is not a speed bar. RN-28 now says that the fresh-clone test's 4-second stand-in deadline is already measured as too tight for the load a seal runs under, so raising it in the test is owed now. No constraint is added for it, and no record moves. Nothing is left unresolved, so this document is Settled (RN-29). At 19: the owner's answer to the fifteenth companion's one item folded in (`products/tracker18/docs/trail/architecture/cycle-15.md` § 3.1). The owner raised it and chose option (a): the timed run leaves the suite and runs where § 10 already gated it, once, at `development-implementation` on the owner's machine, and no test in the suite asserts a speed. QC-48 is restated. It keeps tracker17's obligation and its measurement, says the measurement runs in no gate the project card's `Test command:` runs, and gains a layer-6 walk that fails on a test that calls the harness with the machine's clock. Four tests in `tests/integration/test_timed_run.py` still run the measurement, and taking it out of them is the delivery tier's. § 5's opening, § 9's bullet on what sits outside the layers and § 10's QC-48 rows follow. The answer's words reach two things the item did not name, and each is drafted into this document for the owner to confirm: QC-80's in-browser timing of the 1,000-slab board leaves the suite the same way, and the fresh-clone test's bounds on how long it waits are not speed bars and stay. QC-88's trace gains FDR R-204, the instructions' step for making a socket, which the FDR at version 5 states. No record moves. Two choices wait for the owner in the companion, so this document returns to Draft (RN-28). At 18: the owner's answer to the fourteenth companion's one item folded in (`products/tracker18/docs/trail/architecture/cycle-14.md` § 1.2). The owner chose option (b): the end-to-end layer reaches the container runtime only through the Docker-compatible socket `DOCKER_HOST` names, or else `/var/run/docker.sock`, the gate tool's empty home is unchanged, and shared core's end-to-end exception is widened to a browser a test starts from an image through that socket. ADR-0008 takes the answer and is Accepted; its Consequences also catch up with the PRD at version 4 and the UXD at version 3, which dropped Edge. QC-88 is new: the harness reaches the runtime only through that socket, never through the home or a runtime client's settings, and a leg that cannot reach it fails, naming `DOCKER_HOST`. B-4, § 9's `motion.js` bullet and its second layer-5 bullet follow, and § 10 gains QC-88's row. The widened exception is shared core's to write, the SDD's open question on the runtime is the CTO's to fold, and the instructions' step for making a socket is the Principal PM's (RN-27). Nothing is left for the owner, so the companion is removed and this document is Settled. At 17: the owner's-seat answer to the thirteenth companion's item 1.1 folded in (`products/tracker18/docs/trail/architecture/cycle-13.md` § 1.1, with the reasoning in `products/tracker18/docs/trail/architecture/self_answer-22.md` § 1.1). Chrome and Firefox now run from images built on the machine at setup by one command run with the network on. Each build starts from a base image named by an exact tag committed in the repository, and installs the vendor's current release of the browser with the driver of the same release. A run never builds or pulls. ADR-0008, still Proposed, takes the answer and corrects its count of the vendors' releases. B-4, QC-39, QC-40, QC-74, QC-76, QC-82, § 8's pointer to the setup steps, § 9 and § 10's preamble follow. QC-87 is new: the build installs only signed packages and a matching driver, and keeps the previous image when it cannot. QC-76 drops the Safari leg's `SE_OFFLINE`, because the SDD at version 4 takes the driver manager out of the design. § 10 gains QC-87's row and QC-39's row names the base tag (RN-26). The companion keeps one item, § 1.2, so this document stays Draft. At 16: the owner's answer to the twelfth companion's one item folded in (`products/tracker18/docs/trail/architecture/cycle-12.md` § 3.1). The owner ruled that the end-to-end layer's Chrome, Edge and Firefox come from a container image, not from the machine's own installs, that Safari stays the Mac's own, and that Edge is dropped from the suite and the supported browsers if its image does not set up without trouble on Apple-silicon Macs. This run measured that it does not, so ADR-0008 supersedes ADR-0005: Chrome and Firefox run from Selenium's published images through the machine's container runtime, Safari runs on the Mac, and Edge is in no leg. B-4, QC-39, QC-40, QC-74, QC-76, QC-79, QC-80, QC-82, QC-84, § 9 and § 10's preamble now say so. QC-86 is new: the harness reaches the tracker at its own loopback address and loosens neither its listener nor its `Host` check. Two questions wait for the owner in the companion: how the images are named and kept current, given SRS NFR-11 and C-8 (§ 1.1), and how the layer reaches the container runtime under the house testing rule and the gate tool's empty home (§ 1.2). So ADR-0008 is Proposed and this document returns to Draft. § 10 gains QC-86's row (RN-25). At 15: the owner's-seat answer to the eleventh companion's one item folded in (`products/tracker18/docs/trail/architecture/cycle-11.md` § 3.1, with the reasoning in `products/tracker18/docs/trail/architecture/self_answer-20.md` § 3.1). The PM raised that both records still said the gate tool's empty home carries no Selenium driver cache, and the pinned core now carries it. § 9's layer-5 bullet now gives the dated reading of the core, says that a missing-driver leg under the gate comes from the operator's installs, not from the change or the gate tool, and says that ADR-0005's Consequences read the core of 2026-11-17 and this bullet is the current reading. § 9's `motion.js` bullet now says every leg can catch a parse error under the gate, and that whether any leg runs green there has not been measured. ADR-0005 is Accepted and its decision has not changed, so it is neither rewritten nor superseded. Nothing is left for the owner, so the companion is removed and this document is Settled. § 10 gains no row and no record moves (RN-24). At 14: the owner's answers to the tenth companion's two items folded in (`products/tracker18/docs/trail/architecture/cycle-10.md` §§ 3.1 and 3.2, with the reasoning for 3.2 in `products/tracker18/docs/trail/architecture/self_answer-19.md`). The PM raised both. § 10's three QC-62 rows, formatting, lint and types, were gated at the suite, and no test in the suite runs their commands. The owner chose a gate that runs them over a new test, and left the pick to this record: the three are gated at the project card's `Test command:`, typed in the product root ahead of pytest. `product-card` writes that command from this document, and until it does, nothing runs them; § 10's preamble says so. The same preamble now says the card runs `pytest tests/` alone until `tests/e2e/` holds a test. § 9's Behave README bullet drops the four sentences that said the scenario still clones the commit, because `readme_copy.py` now builds its copy from the files on disk. Nothing is left for the owner, so the companion is removed and this document is Settled. § 10 gains no row and no record moves (RN-23). At 13: the owner's answer to the ninth companion's one item folded in (`products/tracker18/docs/trail/architecture/cycle-9.md` § 3.1, with the reasoning in `products/tracker18/docs/trail/architecture/self_answer-18.md` § 3.1). The PM raised it against § 9. The fresh-clone test no longer reads the saved tasks under `data/`, and § 9's bullet now says so: the test reads one thing of the machine, the system's own tools, and both reads version 8 turned down are out. The bullet names the four tests that fail when a run would write into the operator's saved tasks, as the reason the comparison could go. The Review Notes that record the read stay as history. Nothing is left for the owner, so the companion is removed and this document is Settled. § 10 gains no row and no record moves (RN-22). At 12: the owner's answers to the eighth companion's two items folded in (`products/tracker18/docs/trail/architecture/cycle-8.md` §§ 3.1 and 3.2, with the reasoning in `products/tracker18/docs/trail/architecture/self_answer-17.md`). Both items were raised by the PM against § 9. § 9's fresh-clone bullet now says what the test does: it builds the repository it clones from the index's listing of the product's files, less the listed files missing on disk, so a run checks the edit in hand for a tracked file, and a file never staged is not copied. The test reads no commit of the repository's history and no `HEAD`. It reads two things of the machine, its tools and the files under `data/`, and the `data/` read, still turned down, stays until the delivery tier takes it out. A new § 9 bullet holds the Behave README scenarios' copy to the same rule: it is to be built from the files on disk, holding every file of the repository that holds the tracker at its own path, and § 9 says it still clones the commit until `readme_copy.py` changes. Nothing is left for the owner, so the companion is removed and this document is Settled. § 10 gains no row and no record moves (RN-21). At 11: the owner's answer to the seventh companion's one item folded in (`products/tracker18/docs/trail/architecture/cycle-7.md` § 3.1). The owner records a dated exception under QC-40 for Chromium 158.0.8127.18, the build `playwright==1.65.1` installs in `.behave/`, against the Critical sets in Chrome's Stable posts of 2026-11-11 and 2026-11-17. It holds until the pin moves to a build that carries both sets, and no later than 2027-01-15. RN-20 is that exception, with its reason, its end and the test for when a build carries a set. QC-40's rule is unchanged, and its trace now points at RN-20. Nothing is left for the owner, so the companion is removed and this document is Settled. § 10 gains no row and no record moves (RN-20). At 10: no answer folded. The PM raised an item on QC-40, the companion's item 3.1. The browser build that `.behave/`'s pin installs, Chromium 158.0.8127.18 from `playwright==1.65.1`, is past the Critical sets in Chrome's Stable posts of 2026-11-11 and 2026-11-17, and no Playwright release carries both. QC-40 leaves the next move to the owner, and the first set's 30-day window closes on 2026-12-11. The owner's-seat round left the item for the owner, with a worked answer (`products/tracker18/docs/trail/architecture/self_answer-13.md` § 3.1). The item is unanswered, so this document returns to Draft. QC-40 is unchanged, no trail cycle is written, § 10 gains no row and no record moves (RN-19). At 9: the owner's answer to the sixth companion's one item folded in (`products/tracker18/docs/trail/architecture/cycle-6.md` § 2.1). The fresh-clone test keeps the real `git`, `/bin/sh` and command folders, for the whole file, and fails, never skips, where one is missing. The owner confirmed the outcome and changed the framing: the test is not a unit test, real resources belong above layer 1, and § 9 records it as a layer-2 test using what its layer allows, not as an exception to a unit rule. The pinned core's machine rule still names the system's own tools for every layer, and a finding records that gap for shared core. Nothing is left for the owner, so the companion is removed and this document is Settled. § 10 gains no row and no record moves (RN-18). At 8: the owner's-seat answer to the fifth companion's item 2.2 folded in (`products/tracker18/docs/trail/architecture/cycle-5.md` § 2.2, with the reasoning in `products/tracker18/docs/trail/architecture/self_answer-9.md` § 2.2). The fresh-clone test's read of the repository's history and its read of the saved tasks under `data/` are turned down, and § 9's bullet says so, with the answer's addition: the copy the test clones takes only files on disk when it runs, and keeps the product at `products/tracker18/`. The test itself is the delivery tier's to change, and until it does both reads are still in it. Item 2.1, the tools, is still the owner's, and its draft now covers the whole test file, its stand-in cases included (`products/tracker18/docs/trail/architecture/self_answer-10.md` § 2.1). The document stays Draft, § 10 gains no row and no record moves (RN-17). At 7: no answer folded. The next owner's-seat round split the companion's item 2.1 in two (`products/tracker18/docs/trail/architecture/self_answer-8.md` § 2.1, § 2.2). Removing the fresh-clone test's read of the repository's history and its read of the saved tasks under `data/` only applies the house testing rule, and is now item 2.2. Keeping its use of the system's tools is an exception only the owner can grant, and is all item 2.1 now asks. § 9's bullet says so, carries 2.2's draft, and says the commit-time isolation check does not catch a read of `HEAD` made while the test runs. Item 2.1 is rewritten to ask only about the tools. Nothing was answered, so the document stays Draft, no trail cycle is written, § 10 gains no row and no record moves (RN-16). At 6: a correction, with no answer folded. The next owner's-seat round left the companion's item 2.1 for the owner and found that § 9's bullet on the fresh-clone test missed one of its reads (`products/tracker18/docs/trail/architecture/self_answer-7.md` § 2.1). Checked against the test file, the test also reads the operator's saved tasks under `data/`, before and after its run. The bullet now names three forbidden reads, not two, and none of them is decided. Item 2.1 is rewritten to match, with a draft that keeps one read and removes two. The document stays Draft. § 10 gains no row and no record moves (RN-15). At 5: the owner's answer to the fourth companion's one item folded in (`products/tracker18/docs/trail/architecture/cycle-4.md` § 3.1, with the reasoning in `products/tracker18/docs/trail/architecture/self_answer-6.md` § 3.1). The PM raised that § 9 named layer 5 as the only test that reads the machine, and the fresh-clone test reads it too. § 9 gains a bullet that says what that test reads, with the answer's three corrections, and keeps it out of the owner's layer-5 exception, which covers the end-to-end layer only. Whether its two forbidden reads are accepted is the owner's, and waits in the companion as item 2.1, so this document returns to Draft. § 10 gains no row and no record moves (RN-14). At 4: the owner's answer to the third companion's one item folded in (`products/tracker18/docs/trail/architecture/cycle-3.md` § 3.1, with the reasoning in `products/tracker18/docs/trail/architecture/self_answer-5.md` § 3.1). The PM raised that QC-40 named no dependency audit. QC-40 now names uv's own, `uv audit --locked` over each lock file, run by `development-security` on every change and not by the suite, and § 10 gains its row. The window, the exception path and both review moments stand. No record moves, nothing is left for the owner, the companion is removed and this document stays Settled (RN-13). At 3: the owner's answer to the second companion's one item folded in (`products/tracker18/docs/trail/architecture/cycle-2.md` § 1.1, option (a), read in the corrected form of `products/tracker18/docs/trail/architecture/self_answer-3.md` § 1.1). The end-to-end layer may drive the machine's installed browsers and keep their drivers in the home folder's cache, as an exception to the house testing rule, and the gate tool's empty home is to carry that cache across. Both halves are shared core's, not yet in the pinned core, so ADR-0005 and § 9 now name that dependence instead of an open question. ADR-0005 is accepted, every record is Accepted, and nothing is left for the owner, so the companion is removed and this document is Settled (RN-12). At 2: three of the first companion's four items folded in (`products/tracker18/docs/trail/architecture/cycle-1.md`, with the reasoning in `products/tracker18/docs/trail/architecture/self_answer-1.md`). The carry is confirmed (§ 2.1): tracker17's log is pinned to commit `da7d9b4` as well as its date, and the carry rule now says that a browser or library a carried check names as the one it drives is tracker17's, which settles the carried QC-63's Chromium line. No Node gate for `motion.js` is confirmed (§ 2.2), and QC-84 and § 9 now name the departing-mark test as the one check that fails when the script does not parse. `behave` through the browser is confirmed (§ 2.3), and § 9 is corrected: once the card reads `behave`, the chain's QA step writes scenarios and the close runs them before every seal. ADR-0001 and ADR-0003 are accepted. One item, the gate tool's missing Selenium driver cache, still waits for the owner (RN-11). At 1: first authoring. It carries tracker17's constraint set at version 33 by reference (ADR-0001), restates the nine entries tracker18 changes (QC-1, QC-7, QC-11, QC-23, QC-27, QC-34, QC-39, QC-40, QC-46), and adds QC-65 to QC-85 for the surface: its files and values, the one script and what it may reach, the fonts and their licences, the display choices on the root, the view transitions, the four-browser end-to-end layer, and the page for unreadable saved data. The Behave call is `behave`, reached through the browser. Four items wait for the owner in the companion.
**Inputs read:** SRS Settled (version 5; no commit to it since version 28 of this document read it; not re-read) · SDD Settled (version 9; no commit to it since; not re-read) · FDR Settled (version 6; no commit to it since; not re-read) · PRD Settled (version 5; no commit to it since; not re-read) · UXD Settled (version 4; no commit to it since; not re-read) · CONTENT Settled (version 6; its Version line and its two lines for a browser whose first pointer press missed the button it was aimed at, found by search) · finish line no Status line (no commit to it since version 28; read in full) · tracker18 doctrine no Status line (unchanged; stamped, unfilled) · the decision log, ADR-0005 and ADR-0008 Superseded and the rest Accepted (no commit to it since version 28; the index read) · the twenty-fifth companion, its item 2.1 raised by a `companion-self-answer` run and its item 3.1 raised by the PM, both answered in the owner's seat, and architecture trail self-answer report 36 (no Status line) · project card no Status line (no commit to it since version 28; read in full) · tracker17's NFDR Settled (version 34; QC-19 and QC-64 read, QC-64 unchanged since version 33) · the pinned `testing_doctrine.md` (version 2.13.1; § *Below end-to-end, a test's double is the language's checked library mock* and § *A fake is verified against its port's contract*) and `languages/python/testing.md` § Rules, its two bullets on the seam and the contract suite · `tests/unit/test_e2e_drivers.py` and `tests/unit/test_e2e_webkit.py`, their classes and imports, `tests/unit/`'s other `test_e2e_` modules' classes, a search of `tests/` and `.behave/` for imports of `selenium` and `playwright`, `tests/architecture/test_selenium_imports.py`'s docstring, `tests/architecture/test_contract_fakes.py`'s docstring, and `tests/e2e/failures.py`'s `StartPressMissed` (no Status line). At 28: SRS Settled (version 5; no commit to it since version 27 of this document read it; not re-read) · SDD Settled (version 9; no commit to it since; not re-read) · FDR Settled (version 6; no commit to it since; not re-read) · PRD Settled (version 5; no commit to it since; not re-read) · UXD Settled (version 4; no commit to it since; not re-read) · CONTENT Settled (version 5; what changed since version 4 read: its Version line and Message patterns' *A browser that did not start* and *The release line*) · finish line no Status line (no commit to it since version 27; read in full) · tracker18 doctrine no Status line (unchanged; stamped, unfilled) · the decision log, ADR-0005 and ADR-0008 Superseded and the rest Accepted (no commit to it since version 27; not re-read) · the twenty-fourth companion, its one item 3.1 raised by the Architect and answered in the owner's seat, and architecture trail self-answer report 35 (no Status line) · project card no Status line (no commit to it since version 27; read in full). At 27: SRS Settled (version 5; no commit to it since version 26 of this document read it; § 8's first rule and AC-2 re-read) · SDD Settled (version 9; what changed since version 8 read by diff: its Version and Inputs read lines, § 4 TS-1, § 9 TO-8, § 12, RN-36 and RN-37; the Open Questions re-read) · FDR Settled (version 6; no commit to it since; not re-read) · PRD Settled (version 5; no commit to it since; not re-read) · UXD Settled (version 4; what changed since version 3 read by diff: UX-S1, UX-S12, RN-16 and RN-17) · CONTENT Settled (version 4; its Version line and its pattern for the end-to-end run's lines found by search) · finish line no Status line (no commit to it since version 26; read in full) · tracker18 doctrine no Status line (unchanged; stamped, unfilled) · the decision log, ADR-0005 and ADR-0008 Superseded and the rest Accepted (the index and ADR-0009 read in full; ADR-0009 changed since version 26 by commit `a4e6a253`, its *Consequences* bullet on the harness) · the twenty-third companion, its two items 3.1 and 3.2 raised by the PM and answered in the owner's seat, and architecture trail self-answer report 34 (no Status line) · project card no Status line (no commit to it since version 26; read in full) · `pyproject.toml` (no Status line; `playwright==1.65.2` and `selenium==4.53.0`) · `tests/e2e/`'s listing, `drivers.py` and `webkit.py`'s method names, and a search of `tests/e2e/` for `dispatch_event`, `force=True`, `.click()` and `dispatchEvent` (no Status line; `webkit.py` is the WebKit adapter; `pages.py` dispatches `input` and `change` events) · `tests/architecture/test_e2e_no_skip.py`'s docstring and walk (no Status line). At 26: SRS Settled (version 5; what changed since version 4 re-read: its Version line, § 3.3 FR-44, § 4.6 NFR-11, § 4.7 NFR-13 and NFR-16, § 5.3, § 8's three rules, AC-2 and RN-23) · SDD Settled (version 8; its Version and Inputs read lines, § 1's browser bullet, § 4 RT-4 and TS-1, § 9 TO-3 to TO-9, § 10 RC-1, § 11 R-1 to R-12, § 12, RN-33 to RN-35 and the Open Questions re-read) · FDR Settled (version 6; its Version and Inputs read lines, R-138 to R-140, R-200 to R-208 and OOS-26 re-read) · PRD Settled (version 5; its Version line read) · UXD Settled (version 3; no commit to it since; not re-read) · finish line no Status line (read in full, after its third round) · tracker18 doctrine no Status line (unchanged; stamped, unfilled) · the decision log at intake, ADR-0005 Superseded and the rest Accepted (the index and ADR-0008 read in full; ADR-0003's *Dependence* and the Safari lines of ADR-0001 and ADR-0004 read) · the twenty-second companion, its one item 3.1 raised by the PM, its answer slot holding the owner's ruling as the PM recorded it and carrying neither mark (no Status line) · PRD trail cycle 5 and SDD trail cycle 7 (answered rounds, no Status line; their answer slots read) · project card no Status line (read in full; its `Test command:` and `Behave:` lines unchanged) · `pyproject.toml` (no Status line; `selenium==4.53.0` and no `playwright`) · `tests/e2e/`'s listing, `drivers.py`, `conftest.py` and `legs.py` (no Status line; a Safari leg through `/usr/bin/safaridriver`, added on a Mac only, and no WebKit adapter) · `testing_doctrine.md` version 2.12.0 (no Status line; § *A test reads nothing of the machine it runs on*, its paragraph on Playwright's browser folder) · `<CORE>/tools/empty_home.py` version 1.2.0 (no Status line; `PLAYWRIGHT_BROWSERS_PATH`). At 25: SRS Settled (version 4; no commit to it since version 21 of this document read it; not re-read) · SDD Settled (version 7; no commit to it since version 21; not re-read) · FDR Settled (version 5; no commit to it since; not re-read) · PRD Settled (version 4; no commit to it since; not re-read) · UXD Settled (version 3; no commit to it since; not re-read) · finish line no Status line (no commit to it since version 22; read in full) · tracker18 doctrine no Status line (unchanged; stamped, unfilled) · the decision log, ADR-0005 Superseded and the rest Accepted (no commit to it since version 22; searched for `remote automation` and `safaridriver`, and no record says the setting is off) · the twenty-first companion, its one item 3.1 raised by the PM and answered in the owner's seat, and architecture trail self-answer report 32 (no Status line) · project card no Status line (no commit to it since version 24; read in full) · this document's § 5 QC-82 (its fail-and-do-not-skip rule for Safari's driver not turned on; unchanged). At 24: SRS Settled (version 4; no commit to it since version 21 of this document read it; not re-read) · SDD Settled (version 7; no commit to it since version 21; not re-read) · FDR Settled (version 5; no commit to it since; not re-read) · PRD Settled (version 4; no commit to it since; not re-read) · UXD Settled (version 3; no commit to it since; not re-read) · finish line no Status line (no commit to it since version 22; read in full) · tracker18 doctrine no Status line (unchanged; stamped, unfilled) · the decision log, ADR-0005 Superseded and the rest Accepted (no commit to it since version 22; searched for `tests/e2e/`, and no record says the folder holds no test) · the twentieth companion, its four items 3.1 to 3.4 raised by the PM and answered in the owner's seat, and architecture trail self-answer report 31 (no Status line) · project card no Status line (its `Test command:` ends with `uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/`; read in full) · `tests/e2e/test_smoke.py` (no Status line; one test, `test_the_first_page_opens`, which relies on no script) · `web/surface/`'s listing (`.gitkeep` alone; no `motion.js` tracked in the product) · `tests/` (no test named for QC-84's departing mark). At 23: SRS Settled (version 4; no commit to it since version 21 of this document read it; not re-read) · SDD Settled (version 7; no commit to it since version 21; not re-read) · FDR Settled (version 5; no commit to it since; not re-read) · PRD Settled (version 4; no commit to it since; not re-read) · UXD Settled (version 3; no commit to it since; not re-read) · finish line no Status line (no commit to it since version 22; read in full) · tracker18 doctrine no Status line (unchanged; stamped, unfilled) · the decision log, ADR-0005 Superseded and the rest Accepted (no commit to it since version 22; its index read) · the nineteenth companion, its one item 3.1 raised by the PM and answered in the owner's seat, and architecture trail self-answer report 30 (no Status line) · project card no Status line (no commit to it since version 22; read in full) · `tests/architecture/test_harness_timers.py` (no Status line; `test_no_test_in_the_suite_calls_the_harness_with_no_timer` at line 828) · `tests/integration/test_timed_run.py` (no Status line; every call of `harness.main` hands in a timer, and none reads `harness.main(tmp_path)`). At 22: SRS Settled (version 4; no commit to it since version 21 of this document read it; not re-read) · SDD Settled (version 7; no commit to it since version 21; not re-read) · FDR Settled (version 5; no commit to it since; not re-read) · PRD Settled (version 4; no commit to it since; not re-read) · UXD Settled (version 3; no commit to it since; not re-read) · finish line no Status line (no commit to it since version 21; read in full) · tracker18 doctrine no Status line (unchanged; stamped, unfilled) · the decision log, ADR-0005 Superseded and the rest Accepted (no commit to it since version 21; its index read) · the eighteenth companion, its one item 3.1 raised by the PM and answered in the owner's seat, and architecture trail self-answer report 29 (no Status line) · project card no Status line (no commit to it since version 21; read in full) · `tests/timed_run.py` (no Status line; seventeen functions named `main`, `measure_…` or `timed_…` take `timer`, five with a default) · `tests/integration/test_timed_run.py` (no Status line; its four calls of `main` with no timer). At 21: SRS Settled (version 4; no commit to it since version 20 of this document read it; not re-read) · SDD Settled (version 7; what changed since version 6 read by diff: its Version and Inputs read lines, § 3's units paragraph, § 6 `first-board`'s artifact line, RN-6's addition, RN-30 and RN-31) · FDR Settled (version 5; no commit to it since; not re-read) · PRD Settled (version 4; no commit to it since; not re-read) · UXD Settled (version 3; no commit to it since; not re-read) · finish line no Status line (no commit to it since version 20; read in full) · tracker18 doctrine no Status line (unchanged; stamped, unfilled) · the decision log, ADR-0005 Superseded and the rest Accepted (no commit to it since version 20; its index read) · the seventeenth companion, its one item 3.1 raised by the PM and answered in the owner's seat, and architecture trail self-answer report 28 (no Status line) · project card no Status line (its `Languages:` line reads `Python, JavaScript, Shell`; read in full) · `images/`'s listing (`build.sh`, `chrome/Dockerfile`, `firefox/Dockerfile`, and nothing else; `bash -n images/build.sh` exits 0) · `tests/conftest.py` (no Status line; `_SKIPPED_ROOT_FOLDERS` holds `tests`, `.behave` and `.venv`) · `tests/architecture/test_shapes.py` and `tests/architecture/test_image_definitions.py` (no Status line; `test_the_top_level_parts_are_the_five_the_sdd_names`, `test_exactly_two_definitions_are_committed` and `test_a_tree_with_no_definition_fails_each_check`) · `<CORE>/doctrine/engineering/languages/shell/quality_gates.md` (no Status line; its parse gate). At 20: SRS Settled (version 4; no commit to it since version 19 of this document read it; not re-read) · SDD Settled (version 6; no commit to it since version 19; not re-read) · FDR Settled (version 5; no commit to it since version 19; not re-read) · PRD Settled (version 4; no commit to it since; not re-read) · UXD Settled (version 3; no commit to it since; not re-read) · finish line no Status line (no commit to it since version 19; read in full) · tracker18 doctrine no Status line (unchanged; stamped, unfilled) · the decision log, ADR-0005 Superseded and the rest Accepted (no commit to it since version 19; its index read) · the sixteenth companion, its two items 2.1 and 2.2 each confirmed with an addition, and architecture trail self-answer report 27 (no Status line) · project card no Status line (unchanged since version 19; read in full) · the instance finding of 2026-11-21 on a real-clock test in the gate suite (no Status line; its lines on a fixed deadline read) · `tests/integration/test_fresh_clone.py` (no Status line; `STAND_IN_DEADLINE_SECONDS = 4` at line 456). At 19: SRS Settled (version 4; no commit to it since version 17 of this document read it; § 4.1 NFR-1 re-read) · SDD Settled (version 6; what changed since version 4 read by diff, § 4 TS-1, RT-4, § 11 R-11 and the Open Questions among it; § 6 S-1's bar and every slice's `python3 tests/timed_run.py` line re-read) · FDR Settled (version 5; what changed since version 3 read by diff: R-138, R-200, R-204, PD-8 and RN-14) · PRD Settled (version 4; no commit to it since version 18 of this document read it; not re-read) · UXD Settled (version 3; no commit to it since; not re-read) · finish line no Status line (no commit to it since version 18; read in full) · tracker18 doctrine no Status line (unchanged; stamped, unfilled) · the decision log, ADR-0005 Superseded and the rest Accepted (no commit to it since version 18; its index read) · the fifteenth companion, its one item 3.1 raised and answered by the owner, and architecture trail self-answer report 26 (no Status line) · project card no Status line (unchanged since version 18; its `Test command:` runs pytest over `products/tracker18/tests/`, which collects `tests/integration/test_timed_run.py`) · tracker17's NFDR Settled (version 34; QC-48 and its § 10 row) · `tests/timed_run.py` (no Status line; `main` and each measurement default their `timer` to `time.perf_counter`) · `tests/integration/test_timed_run.py` (no Status line; four tests call `main` with no timer, at lines 90, 221, 502 and 803, and assert `"over" not in report`; every other call hands in a timer) · `tests/integration/test_fresh_clone.py` (no Status line; `STAND_IN_DEADLINE_SECONDS`, `README_DEADLINE_SECONDS`, `STOP_BOUND_SECONDS` and the elapsed bound of `test_a_run_that_prints_nothing_fails_at_its_deadline`) · `README.md` (no Status line; no `DOCKER_HOST` and no socket step in it) · `testing_doctrine.md` version 2.12.0 (no Status line; its end-to-end exception still names no container runtime). At 18: SRS Settled (version 4; no commit to it since version 17 of this document read it; not re-read) · SDD Settled (version 4; no commit to it since; its Open Questions re-read) · FDR Settled (version 3; no commit to it since; RN-14 and R-202 re-read) · PRD Settled (version 4; its Version line and its Edge lines read) · UXD Settled (version 3; its Version line read) · finish line no Status line (its round-2 change, which drops Edge, read) · tracker18 doctrine no Status line (unchanged; stamped, unfilled) · the decision log at intake, ADR-0005 Superseded, ADR-0008 Proposed and the rest Accepted (ADR-0008 and the index read in full) · the fourteenth companion, its one item 1.2 answered by the owner, and architecture trail self-answer reports 24 and 25 (no Status line) · project card no Status line (unchanged) · `testing_doctrine.md` version 2.12.0 (no Status line; § *A test reads nothing of the machine it runs on*, whose end-to-end exception still names no container runtime) · `<CORE>/tools/empty_home.py` version 1.2.0 (no Status line; `toolchain_dirs` and `changes`) · `<CORE>/tools/gate_suite.py` (no Status line; its home built from `empty_home.changes`, and no handling of `DOCKER_HOST`) · `tests/e2e/` (holds `fetch_drivers.py` and no test) · `/var/run/docker.sock` on the owner's Mac (a link to the Podman machine's socket under the home folder, read 2026-11-20). At 17: SRS Settled (version 4; what changed since version 3 re-read: § 3.3 FR-44, § 4.6 NFR-11, § 5.3, and C-8) · SDD Settled (version 4; its Version line, § 4 RT-4, § 11 R-4, RN-4, RN-23 and the Open Questions re-read, the rest of what changed since version 3 read by diff) · FDR Settled (version 3; its Version line and R-200 to R-203 re-read) · PRD Settled (version 3; not re-read) · UXD Settled (version 2; not re-read) · finish line no Status line (read in full) · tracker18 doctrine no Status line (unchanged; stamped, unfilled) · the decision log at intake, ADR-0005 Superseded, ADR-0008 Proposed and the rest Accepted (ADR-0005 and ADR-0008 read in full) · the thirteenth companion, its item 1.1 answered in the owner's seat and its item 1.2 unanswered, and architecture trail self-answer report 22 (no Status line) · project card no Status line (unchanged) · `quality_defaults.md` (no Status line; § Dependencies). At 16: SRS Settled (version 3; no commit to it since version 10 of this document read it; § 4.6 NFR-11, § 4.7 NFR-13, § 7, § 8's rules and AC-2 re-read) · SDD Settled (version 3; no commit to it since; not re-read, its Edge lines found by search) · FDR Settled (version 2; no commit to it since; not re-read, its Edge and driver lines found by search) · PRD Settled (version 3; its one Edge line found by search) · UXD Settled (version 2; its one Edge line found by search) · finish line no Status line (no commit to it since version 13; not re-read) · tracker18 doctrine no Status line (unchanged; stamped, unfilled) · the decision log, ADR-0001 to ADR-0007, all Accepted at intake (ADR-0005 read in full) · the twelfth companion, its one item 3.1 raised and answered by the owner, and architecture trail self-answer report 21 (no Status line) · project card no Status line (unchanged since version 15) · `tests/e2e/` (holds `fetch_drivers.py` and no test) · `testing_doctrine.md` version 2.12.0 (no Status line; § *A test reads nothing of the machine it runs on*, its end-to-end exception) · `<CORE>/tools/empty_home.py` version 1.2.0 (no Status line; its opening and `toolchain_dirs`) · tracker17's NFDR Settled (version 34; QC-30 and QC-31) · the manifest lists and tag lists of `selenium/standalone-chrome`, `-firefox`, `-edge` and `-chromium` on Docker Hub (read 2026-11-20) · reports of Google's Chrome Releases posts of 2026-11-03, 2026-11-09 and 2026-11-11 (read 2026-11-20). At 15: SRS Settled (version 3; no commit to it since version 10 of this document read it; not re-read) · SDD Settled (version 3; no commit to it since; not re-read except § 11 R-4) · FDR Settled (version 2; no commit to it since; not re-read) · finish line no Status line (no commit to it since version 13; read in full) · tracker18 doctrine no Status line (unchanged; stamped, unfilled) · the decision log, ADR-0001 to ADR-0007, all Accepted (no commit to it since version 13; ADR-0005's passage on what the suite reads of the machine re-read) · the eleventh companion, its one item 3.1 raised by the PM and answered in the owner's seat, and architecture trail self-answer report 20 (no Status line) · project card no Status line (its `Test command:` now runs the three QC-62 commands in the product root ahead of `pytest products/tracker18/tests/`) · `tests/conftest.py` (no Status line; its rule that keeps `pytest tests/` from collecting `tests/e2e/`) · `tests/e2e/` (holds `fetch_drivers.py` and no test) · `<CORE>/tools/empty_home.py` version 1.2.0 (no Status line; `toolchain_dirs` and `changes`) · `<CORE>/tools/gate_suite.py` (no Status line; its home built from `empty_home.changes`) · `testing_doctrine.md` version 2.12.0 (no Status line; § *A test reads nothing of the machine it runs on*, its end-to-end exception). At 14: SRS Settled (version 3; no commit to it since version 10 of this document read it; not re-read) · SDD Settled (version 3; no commit to it since; not re-read) · FDR Settled (version 2; no commit to it since; not re-read) · finish line no Status line (no commit to it since version 13; not re-read) · tracker18 doctrine no Status line (unchanged; stamped, unfilled) · the decision log, ADR-0001 to ADR-0007, all Accepted (no commit to it since version 13; its index read) · the tenth companion, its item 3.1 answered by the owner and its item 3.2 answered in the owner's seat, and architecture trail self-answer report 19 (no Status line) · project card no Status line (its `Test command:` runs `pytest products/tracker18/tests/` alone) · `tests/conftest.py` (no Status line; its rule that keeps `pytest tests/` from collecting `tests/e2e/`) · `pyproject.toml` (no Status line; its `[tool.mypy]`) · `.behave/features/readme_copy.py` (no Status line; no `rev-parse` and no `HEAD` read; its docstring) · `product-card`'s prompt § *`Test command:`*, and the steps of `development-plan`, `development-code-integrity` and `development-security` (no Status line; which of them run a command, and which command). At 13: SRS Settled (version 3; no commit to it since version 10 of this document read it; not re-read) · SDD Settled (version 3; no commit to it since; not re-read) · FDR Settled (version 2; no commit to it since; not re-read) · tracker18 doctrine no Status line (unchanged; stamped, unfilled) · the ninth companion, its one item 3.1 raised by the PM and answered in the owner's seat, and architecture trail self-answer report 18 (no Status line) · `tests/integration/test_fresh_clone.py` (no Status line; no `_data_state`, no `PRODUCT_ROOT / "data"` and no saved-task read in it; the two named checks at lines 428 and 444; `_clone` runs `git ls-files` with `check=True`) · `tests/integration/test_saved_data.py` and `tests/architecture/test_reach.py` (no Status line; the two named tests, at lines 211 and 195) · `.behave/features/readme_copy.py` (no Status line; `clone_repository` still reads `rev-parse HEAD`, lines 161–162). At 12: SRS Settled (version 3; no commit to it since version 10 of this document read it; not re-read) · SDD Settled (version 3; no commit to it since; not re-read) · FDR Settled (version 2; no commit to it since; not re-read) · finish line no Status line (read in full; unchanged since version 5) · tracker18 doctrine no Status line (unchanged; stamped, unfilled) · the eighth companion, its two items 3.1 and 3.2 answered by the owner, and architecture trail self-answer report 17 (no Status line) · `tests/integration/test_fresh_clone.py` (no Status line; `_clone`, lines 185–211, and `_data_state`, lines 459, 523 and 536; no `rev-parse` and no `HEAD` read in it) · `.behave/features/readme_copy.py` (no Status line; its docstring, lines 1–6, and `clone_repository`, lines 158–166) · `.behave/features/the_readme_runs_tracker17_beside_tracker18.feature` (no Status line; its copy's top and `127.0.0.1:8017`) · `<CORE>/tools/check_test_isolation.py` version 1.3.0 (no Status line; its `TEST_FILE` pattern and its four kinds of hit). At 11: SRS Settled (version 3; no commit to it since version 10 of this document read it; not re-read) · SDD Settled (version 3; no commit to it since; not re-read) · FDR Settled (version 2; no commit to it since; not re-read) · finish line no Status line (read in full; unchanged since version 5) · tracker18 doctrine no Status line (unchanged; stamped, unfilled) · the seventh companion, its one item 3.1 answered by the owner, and architecture trail self-answer reports 13 and 16 (no Status line) · tracker17's companion item 2.1 (no Status line; the terms the owner's answer adopts) · `system/projects/tracker18/docs/2026-11-19_behave-browser-build.md` (no Status line; the builds and posts it read on 2026-11-19) · `.behave/pyproject.toml` (no Status line; line 8, its `playwright` pin) · tracker17 NFDR Settled (version 33; QC-40, its dated-exception path). At 10: SRS Settled (version 3; no commit to it since version 9 of this document read it; not re-read) · SDD Settled (version 3; no commit to it since; not re-read) · FDR Settled (version 2; no commit to it since; not re-read) · finish line no Status line (read in full; unchanged since version 5) · tracker18 doctrine no Status line (unchanged; stamped, unfilled) · the seventh companion, its one item 3.1 raised by the PM and unanswered, and architecture trail self-answer report 13 (no Status line) · `.behave/pyproject.toml` (no Status line; its `playwright` pin). At 9: SRS Settled (version 3; no commit to it since version 8 of this document read it) · SDD Settled (version 3; no commit to it since) · FDR Settled (version 2; no commit to it since) · finish line no Status line (unchanged since version 5) · tracker18 doctrine no Status line (unchanged) · the sixth companion, item 2.1 answered by the owner, and architecture trail self-answer reports 11 and 12 (no Status line) · `tests/integration/test_fresh_clone.py` (no Status line; no commit to it since version 7 read it; no skip in it) · `testing_doctrine.md` version 2.10.0 (no Status line; its layers table, § *A unit test hands its unit fakes and touches nothing real*, § *A fake is verified against its port's contract* and § *A test reads nothing of the machine it runs on*). At 8: SRS Settled (version 3; no commit to it since version 7 of this document read it) · SDD Settled (version 3; no commit to it since) · FDR Settled (version 2; no commit to it since) · finish line no Status line (unchanged since version 5) · tracker18 doctrine no Status line (unchanged) · the fifth companion, item 2.2 answered in the owner's seat and item 2.1 unanswered, and architecture trail self-answer reports 9 and 10 (no Status line) · `tests/integration/test_fresh_clone.py` (no Status line; no commit to it since version 7 read it; `commands_environment`, `run_fresh_clone`, `_stand_in_source` and `_stand_in_run`). At 7: SRS Settled (version 3; no commit to it since version 6 of this document read it) · SDD Settled (version 3; no commit to it since) · FDR Settled (version 2; no commit to it since) · finish line no Status line (unchanged since version 5) · tracker18 doctrine no Status line (unchanged) · the fifth companion, still unanswered, with item 2.2 added by architecture trail self-answer report 8 (no Status line) · `tests/integration/test_fresh_clone.py` (no Status line; `_clone`, `_data_state`, `_stand_in_source`, `first_line_findings` and `page_findings`) · `tests/unit/test_address.py` and `tests/integration/test_saved_data.py` (no Status line; their checks of `DEFAULT_LOCATION`) · `persistence/saved_data.py` (no Status line; `DEFAULT_LOCATION`) · `<CORE>/tools/check_test_isolation.py` (its opening, the `commit` kind). At 6: SRS Settled (version 3; no commit to it since version 5 of this document read it) · SDD Settled (version 3; no commit to it since) · FDR Settled (version 2; no commit to it since) · finish line no Status line (unchanged since version 5) · the fifth companion, unanswered, and architecture trail self-answer report 7 (no Status line) · `tests/integration/test_fresh_clone.py` (no Status line; `_clone`, `_data_state`, `_stand_in_source` and the main test) · `testing_doctrine.md` § *A test reads nothing of the machine it runs on* (no Status line) · `.gitignore` (its `data/` line). At 5: SRS Settled (version 3; no commit to it since version 4 of this document read it; FR-4 and C-7 as the test names them) · SDD Settled (version 3; no commit to it since) · FDR Settled (version 2; no commit to it since) · finish line no Status line (read in full; unchanged) · the fourth companion, opened by the PM and answered in the owner's seat, and architecture trail self-answer report 6 (no Status line) · `tests/integration/test_fresh_clone.py` (no Status line; its opening, `commands_environment`, `_clone` and `address_finding`) · `testing_doctrine.md` § *A test reads nothing of the machine it runs on* (no Status line). At 4: SRS Settled (version 3; no commit to it since version 3 of this document read it) · SDD Settled (version 3; no commit to it since) · FDR Settled (version 2; no commit to it since) · the third companion, opened by the PM and answered, and architecture trail self-answer report 5 (no Status line) · tracker17 NFDR Settled (version 33; QC-40 in full) · `development-security`'s SKILL.md (its audit steps, no Status line) · `nfdr_template.md` § 2 (its *Advisory exception record* line) · `uv audit --help` at uv 0.11.14. At 3: SRS Settled (version 3; its header, and no commit to it since version 2 of this document read it) · SDD Settled (version 3; its header, and no commit to it since) · FDR Settled (version 2; its header, and no commit to it since; no `fdr_open_issues.md` beside it) · finish line no Status line (`finish_line_template.md` carries none; read in full) · tracker18 doctrine no Status line (stamped, unfilled) · project card no Status line (its `Languages:` now reads `Python, JavaScript`, its `Behave:` reads `behave`, and its `Test command:` prefixes the product path) · the second companion, answered, and architecture trail self-answer reports 2 to 4 (no Status line) · `<CORE>/tools/empty_home.py` version 1.1.0 (its opening and `toolchain_dirs`) · `testing_doctrine.md` § *A test reads nothing of the machine it runs on* (no Status line) · the finding `docs/findings/2026-11-17_the-empty-home-carries-no-selenium-driver-cache.md` (no Status line). At 2: SRS Settled (version 3) · SDD Settled (version 3; no `SDD_open_issues.md` beside it when read) · FDR Settled (version 2; no `fdr_open_issues.md` beside it when read) · PRD Settled (version 3; § Core Features, § Data & Privacy and § Risks read) · UXD Settled (version 2; its headings read) · DESIGN Settled (version 4; its header and headings read) · CONTENT Settled (version 2; its header and headings read) · finish line no Status line (`finish_line_template.md` carries none) · tracker18 doctrine no Status line (stamped, unfilled) · project card no Status line (its `Languages:` line still reads `<blank>`) · tracker17 NFDR Settled (version 33; §§ 1–10 read, its Review Notes not) · tracker17 decision log no Status line (at commit `da7d9b4`; its index; ADR-0001 and ADR-0003 in full, ADR-0013 in part, and the dependence lines of the other carried records) · architecture trail cycle 1 and self-answer report 1 (an answered round, no Status line; read at version 2) · tracker17 NFDR QC-63 in full (read at version 2, for the carry rule's browser sentence)

> The NFDR is the product's **standing obligations, consolidated and verifiable**: every quality
> constraint a change is checked against, derived from the SRS, the SDD, the FDR and the ADR — never
> invented here. It is updated in place with versioning (unlike the ADRs, which supersede).
> **Every entry carries a stable typed ID** (`QC-n`, never reused or renumbered), **a
> `verified by:` tail** naming the command, test layer, or review gate that fails when the
> obligation is broken, and **an inline trace tag** naming the upstream fact it realizes
> (`SRS NFR-n`/`C-n`, `SDD § 4`, an ADR record, or a doctrine default). An entry with no
> nameable verification is not yet an entry. A conditional section that does not bind this product
> is declared not applicable with the reason — never silently omitted. **`Inputs read:` names every
> upstream document this revision read and the status it carried at the time** — an obligation
> derived from a Draft source is still binding, and the line is how a later reader knows which ones
> were.

`SRS`, `SDD`, `FDR`, `PRD` and `UXD` below are `products/tracker18/docs/SRS.md`, `SDD.md`, `fdr.md`,
`PRD.md` and `UXD.md`. `ADR-n` is the record of that number in `products/tracker18/docs/adr/`;
tracker17's records are written "tracker17's ADR-n". Paths to code are relative to the product
root, `products/tracker18/`. Test layers are `<CORE>/doctrine/engineering/testing_doctrine.md`'s,
realized in § 9; "layer 6" is a plain pytest module under `tests/architecture/`, which
`pytest tests/` runs.

**What this document carries from tracker17's NFDR.** tracker18 meets every entry of
`products/tracker17/docs/nfdr.md` at version 33, QC-1 to QC-64, reading "tracker17" as "tracker18"
and `products/tracker17/` as `products/tracker18/`, except the entries this document restates under
the same ID. Where this document restates an entry, its text governs. Inside a carried entry:

- a `QC-n` names this document's entry of that ID;
- a command, a test layer, a module path and a test name are read in tracker18's product root, where
  the copied code holds them (ADR-0007);
- every trace tag, `ADR-n`, review note, trail path, commit and measured result is tracker17's own,
  and records where the obligation came from and when it was met in tracker17. It is not evidence
  that tracker18 meets it. A carried entry is met in tracker18 once the slice that copies its module
  has landed and its check passes there;
- a browser or a library that a carried entry names as the one its end-to-end check drives is
  tracker17's measured result too. tracker18's layer 5 is § 9's: Chrome and Firefox from images
  built on the machine at setup, through Selenium, and headless WebKit through Playwright, from the
  build its pinned release bundles (ADR-0009). tracker17's QC-63 is the case found: its "Chromium 158.0.8127.18 under
  `playwright==1.65.1`" says what tracker17's history tests ran on, and binds nothing here.

The carried entries are QC-2 to QC-6, QC-8 to QC-10, QC-12 to QC-22, QC-24 to QC-26, QC-28 to
QC-33, QC-35 to QC-38, QC-41 to QC-45, QC-47, QC-49 to QC-63. tracker17's NFDR § 2's trust boundaries B-1
to B-3, § 3's declaration and § 4's opening paragraph carry with them; § 2 below restates B-4. A
later change to tracker17's NFDR, or to its decision log after commit `da7d9b4`, reaches tracker18
only when this document or one of its records says so (ADR-0001). New entries start at QC-65.

---

## 1. Structural integrity

### 1.1 Architectural invariants

- **QC-1:** *(restated)* The product's code is six parts: five at the product root — the directories
  `domain/`, `application/`, `persistence/` and `web/`, and `main.py` — and the surface, the
  directory `web/surface/`. With them sit `errors.py` and `tests/`. They form two units: the product
  root as one Python package, and `web/surface/` as a directory nothing builds. The root may also
  hold `.behave/`, the Behave scenario folder: test code with its own Python setup,
  `.behave/pyproject.toml` and `.behave/uv.lock`, outside both units, and no part of the tracker. The
  root may also hold `images/`: the two image build definitions, `images/chrome/Dockerfile` and
  `images/firefox/Dockerfile`, and the bash command that builds both, `images/build.sh`. They are
  setup tooling for the end-to-end suite, outside both units, and no part of the tracker. No other
  top-level code part exists. The five Python parts stand as the four layers SDD § 3 names, the two
  ports are contracts `application/` states, and the surface is an adapter's asset beside `web`.
  — *verified by:* layer 6, the root listing test of tracker17's QC-1, as copied, which fails on a
  package or module outside that set, on the source walk it describes; and QC-65's listing of
  `web/surface/`. The listing test names no `images/`, and none is owed: the source walk in
  `tests/conftest.py` skips only `tests/`, `.behave/` and `.venv/` at the root, so a Python module
  under `images/` shows up as a seventh part and fails it. The build definitions are held by
  `tests/architecture/test_image_definitions.py`, which fails when the tree holds other than exactly
  two. A file under `images/` that is neither Python nor a build definition fails no test: the
  owner's answer wrote no test for it, and no command yet lists what the folder may hold. It is held
  as a review at `development-design` of a change that touches `images/` *(traces to: ADR-0002; SDD
  § 3, the parts, the units and the folders outside them, the direction of dependence;
  `products/tracker18/docs/trail/architecture/cycle-17.md` § 3.1)*
- **QC-7:** *(restated)* Only a form submission changes the tracker state. A submission is a form
  sent with `method="post"`; a link, a reload and a form sent with `method="get"` are not. A request
  that is not a submission leaves the state unchanged, and every submission, the two display
  choices' included, is answered by sending the browser to a page address built by the one function
  in `web` that builds them. While the tracker serves its saved data, a form sent with
  `method="get"` is answered with its page, 200, with no redirect. While the saved data is
  unreadable, a request QC-31 and QC-32 let through is answered at every address, whatever its
  query, with the one unreadable-data page, 503, `Cache-Control: no-store`, and a form sent with
  `method="get"` gets that answer. Two requests differ: `GET /surface/<path>` for a file the surface
  holds answers that file, 200, in both states, and while the saved data is unreadable a `post`
  marked `same-origin` is sent to a page address, built by the same one function, with its body
  unread.
  — *verified by:* layer 3, the route tests of tracker17's QC-7, as copied: the test that enumerates
  `web`'s routes from `web` itself, the filter test, and the unreadable-data tests, with the
  stylesheet test extended to every file `web/surface/` holds, in both states *(traces to:
  tracker17's ADR-0014; SDD § 4 SF-2, DC-3, DC-4; SRS NFR-4; see RN-3)*
- **QC-11:** *(restated)* Each Core Feature in SDD § 4 TS-3's table whose slice has landed has its
  entry point at the path the table names: a `domain/<feature word>.py` module for the eleven carried
  features and for the two display-choice features, `web/surface/tracker18.css` for the design
  surface, and `web/surface/fonts/README.md` for the fonts. The entry point's opening docstring,
  opening comment or README names the SRS requirements it realizes, every module or file that takes
  part, and the test modules that check it. Every test module names the requirements or acceptance
  criteria it checks. The trace ends at tracker18's own code and tests, never in tracker17's copy.
  — *verified by:* the pointer test of SDD § 4 TS-4, tracker17's `tests/architecture/test_trace.py`
  as copied, which reads TS-3's table from tracker18's `docs/SDD.md` when the suite runs and fails
  when it reads none. It reads a CSS file's opening comment and a README as it reads a docstring,
  and fails on a named path that does not exist, on a named path inside tracker17's copy, on a
  requirement identifier that tracker18's SRS neither states nor carries in its § 3.1 table, and on
  a feature whose slice has landed with no entry point *(traces to: SDD § 4 TS-3, TS-4; SRS NFR-9,
  AC-5; ADR-0007; see RN-3)*
- **QC-65:** `web/surface/` holds `tokens.css`, `tracker18.css`, `motion.js` and `fonts/`, and nothing
  else: no Python module, no second stylesheet, no second script, and no file any step builds. The
  browser reads each file as it stands.
  — *verified by:* layer 6, a test that lists `web/surface/` and fails on a `.py` file at any depth,
  on a `.css` file other than the two, on a `.js` file other than `motion.js`, and on a missing one of
  the four once `first-board` has landed *(traces to: ADR-0002; SDD § 3, the `surface` row and the
  units; § 4 SF-1, MO-3)*
- **QC-66:** `web/surface/tokens.css` is the design system's
  `system/projects/tracker18/material/tracker18-design-system/tokens.css`, byte for byte. A change to
  a token reaches the product only through `DESIGN.md`.
  — *verified by:* layer 1, the test SDD § 11 R-9 names, which compares the two files byte for byte
  *(traces to: SDD § 4 SF-1; § 11 R-9; SRS FR-45)*
- **QC-67:** Every colour, duration, easing, depth, angle, blur, shadow, glow, radius, spacing and
  type level the browser draws is read from `tokens.css` as a custom property. `tracker18.css` is
  the only stylesheet besides it. No page carries a `style` attribute or a `<style>` element. A
  value that is a number per element, a tower's height, is one class per whole percent, and a slab's
  lane is its `data-status`, read by an attribute selector.
  — *verified by:* layer 4, a test over every page `web` builds that fails on a `style` attribute or
  a `<style>` element; and layer 6, a walk of `tracker18.css` that fails on a hex colour, on an
  `rgb()`, `rgba()`, `hsl()`, `hsla()`, `oklch()` or `lab()` call, and on a time value in `ms` or `s`.
  The walk does not read lengths, angles or percentages, because a tower's height classes and the
  grid are percentages the SDD allows; a literal angle or length in place of a token is a review at
  `development-design` for a change to `tracker18.css` *(traces to: ADR-0002; SDD § 4 SF-1, EX-10;
  § 9 TO-6; SDD RN-7; SRS FR-45, AC-34)*
- **QC-68:** Both themes are complete: every custom property `tokens.css` defines has a value under
  `data-theme="night"` and under `data-theme="day"`. The four colour pairs DESIGN § Colors names as
  failing the contrast floor are used nowhere in `tracker18.css`.
  — *verified by:* the integration test and the unit test `two-themes`' bar names (SDD § 6 S-4, the
  command half) *(traces to: SDD § 4 EX-10, EX-20; § 6 S-4; SRS NFR-15; PRD § Risks, the colour
  pairs)*
- **QC-69:** Every page is whole without its script, and refers to nothing outside `/surface/`:
  - its stylesheet links are in the head before any content and name only `/surface/tokens.css`
    and `/surface/tracker18.css`, and its one script is `/surface/motion.js`, loaded with `defer`;
  - no `<script>` element carries code, and no element carries an `on…` event-handler attribute;
  - every interaction is a link or a form submission, so no `<button>` sits outside a `<form>`;
  - no element carries a `tabindex` above 0, and the board's slabs are one list in the board's sort,
    placed into lanes by the stylesheet.
  — *verified by:* layer 4, a test over every page `web` builds, in every state the route test of
  QC-7 reaches, that fails on each clause *(traces to: ADR-0003; SDD § 4 SF-2, SF-3, MO-3, EX-2,
  SEC-3; SRS NFR-12, FR-55, FR-63)*
- **QC-70:** The three type families are files under `web/surface/fonts/`, one directory per family,
  as distributed under the SIL Open Font License 1.1, unconverted. `tracker18.css` declares each
  with `@font-face`, whose every `src` is a `/surface/fonts/` address and whose `font-display` is
  `block`. No font stack names a second family.
  — *verified by:* layer 6, a walk of `tracker18.css` that fails on an `@font-face` `src` outside
  `/surface/fonts/`, on a `font-display` other than `block`, and on a `font-family` value naming
  more than one family or a family other than the three; and layer 5, QC-79's font check. That a
  font file is unmodified is a review at `development-design` for a change under `fonts/`, because
  the distributed files are not in the copy to compare with *(traces to: SDD § 4 FT-1, SF-2; § 9
  TO-7; SDD RN-11; SRS FR-60, FR-62)*
- **QC-83:** Every long motion is stilled to its still form by the root's `data-motion="paused"` and
  by `prefers-reduced-motion: reduce`, and by nothing else; and every move ends within five seconds.
  With motion paused, and again with reduced motion on, no animation on any page is running five
  seconds after the page opened.
  — *verified by:* layer 5, the check of SDD § 4 TS-7 on every screen, in every browser, with motion
  paused and with reduced motion on (SRS AC-25, AC-27); and layer 5, a test on every screen that
  reads every animation the page runs once it has opened and fails on one whose end falls more than
  five seconds after its start while motion is playing, the long motions MO-1 lists excepted *(traces
  to: ADR-0004; SDD § 4 MO-1, MO-2, EX-19; SRS FR-49, FR-50, FR-54;
  `system/experience/visual_restrictions.md`, `motion-can-pause`)*
- **QC-84:** The travel and the theme change are cross-document view transitions, and input reaches
  the live page while one runs. The root carries no transition name except on the theme change. The
  `::view-transition` pseudo-element takes `pointer-events: none`. Where a browser draws no
  cross-document transition, the moved slab fades in over `dur-fast` from its first frame and the
  theme changes with no cross-fade.
  — *verified by:* layer 6, a walk of `tracker18.css` that fails when `@view-transition
  { navigation: auto }` or `::view-transition { pointer-events: none }` is missing once `slab-travel`
  has landed; layer 5, `slab-travel`'s tests: in Chrome and WebKit a second move pressed during
  the travel is saved (SRS AC-29), and in every browser a pointer press on a move button leaves the
  pressed slab the only element carrying the departing mark (SDD § 6 S-2, the command half); and the
  Firefox leg of the same tests, which finds the slab in its new lane with the same words. The
  departing-mark test is also the one check that fails when `motion.js` does not parse (§ 9;
  ADR-0003), so a change that drops it or narrows it to fewer browsers removes that catch, and its
  `development-design` review says so *(traces to: ADR-0004; ADR-0003; ADR-0009; SDD § 4 MO-4, MO-5; § 11
  R-1, R-2; SRS FR-55, NFR-16; `products/tracker18/docs/trail/architecture/cycle-1.md` § 2.2)*
- **QC-85:** A page carries the saved display choices on its root element: `data-theme` only when a
  theme is picked, with `night` or `day`, and `data-motion="paused"` only when motion is paused.
  With no `data-theme`, the stylesheet takes Day's tokens under `prefers-color-scheme: light` and
  Night's otherwise. Where the machine's setting changes a display control's words, both forms are in
  the page and the stylesheet shows one with `display: none` on the other, and each control's
  accessible name contains its visible label.
  — *verified by:* layer 4, a test that builds a page for each of the six combinations of theme pick
  and motion setting and asserts the root's attributes and the controls' strings; layer 5, SRS
  AC-31's test, with the first frame's theme read before any script runs, and AC-35's for each
  choice across two browsers *(traces to: ADR-0006; SDD § 4 DC-1, DC-2, DC-3; SRS FR-58, FR-59,
  FR-63, FR-64)*

### 1.2 Forbidden imports

tracker17's NFDR § 1.2 carries: QC-13 to QC-19, each verified by its layer-6 import walk, and each
walk failing when the directory it walks holds no module. `web/surface/` holds no Python module
(QC-65), so `web/`'s walk reads none there, and the surface's own rules are the two entries below.

- **QC-71:** The surface imports nothing and is imported by nothing. No Python module imports from
  `web/surface/` or opens a file there except to serve it (QC-75). `motion.js` is a classic deferred
  script: it holds no `import` or `export` statement, no `import(` call and no `importScripts`.
  `tracker18.css` imports nothing but `tokens.css`.
  — *verified by:* layer 6, the import walks of QC-13 to QC-17, which fail on an import naming
  `surface`; and a walk of `motion.js` and `tracker18.css` that fails on each named form *(traces to:
  ADR-0002; SDD § 3, the direction of dependence, the `web` row's "Any import of `surface`'s files as
  code")*
- **QC-72:** No module of tracker18, its tests included, imports from tracker17's copy, and none adds
  a path in tracker17's copy to Python's import path. Starting tracker17 as a separate program is not
  an import.
  — *verified by:* layer 6, a walk of every module under the product root, `tests/` and `.behave/`
  included, that fails on any assignment to or call on `sys.path`, on a module loaded from a file
  path through `importlib`, and on a string literal naming `tracker17` as a path segment. Naming
  the top-level imports cannot catch it, because tracker17's parts carry the same names as
  tracker18's *(traces to: ADR-0007; FDR PD-20; SDD § 9 TO-5; SRS NFR-9)*

### 1.3 Layer isolation

tracker17's NFDR § 1.3 carries: QC-20 to QC-22 and QC-24. QC-23 is restated, and the surface's
clause is new.

- **QC-23:** *(restated)* `web` owns listening, the request check, addresses, reading form fields,
  building each whole page as markup in the vocabulary `SM-8` names, and serving the surface's files
  as bytes. It owns no rule, no style, no animation and no script of its own, and keeps no state
  between requests (QC-8). It reaches neither the saved data nor the clock, reads files only inside
  `web/surface/` (QC-75), and writes to the console only at its one failure site (QC-45).
  — *verified by:* layer 6, QC-42, QC-44 and QC-45 over `web/`; layer 4, QC-67's and QC-69's page
  tests, which fail on a style or a script `web` wrote; the no-rule half is a review at
  `development-design` *(traces to: ADR-0002; SDD § 3 `web` row, `SM-8`)*
- **QC-73:** The surface draws and decides nothing. `tracker18.css` writes no word: every `content`
  value is an empty string or `none`. `motion.js` changes no text and moves no focus: it never
  assigns `textContent`, `innerText`, `innerHTML` or `outerHTML`, never calls
  `insertAdjacentHTML`, `insertAdjacentText`, `createTextNode`, `document.write` or `focus()`, and
  sets only the attributes ADR-0003's eight jobs name.
  — *verified by:* layer 6, a walk of `tracker18.css` and `motion.js` that fails on each named form.
  That the attributes `motion.js` sets are only those eight jobs need is a review at
  `development-design` for a change to `motion.js`, because a scanner cannot tell which attribute a
  computed name sets *(traces to: ADR-0003; ADR-0002; SDD § 4 MO-3, EX-2, EX-15; SDD § 3, the
  `surface` row; SRS FR-47)*

### 1.4 Replaceability

tracker17's NFDR § 1.4 carries: QC-25, QC-26, QC-28 and QC-29. QC-27 and QC-64 are restated.

- **QC-27:** *(restated)* Replacing how the pages look and move — the stylesheet, the script, the
  fonts, the tokens or the markup vocabulary — touches `web/surface/` and `web`'s page builders only.
  `domain`, `application`, `persistence` and `main.py` do not change, and no test above the page
  layer changes. Dropping the script touches `web/surface/` and the page policy only.
  — *verified by:* review at `development-design` when a change touches `web/surface/` or `web`'s
  page builders. No test can exercise a swap that has not happened; QC-14, QC-16 and QC-71 keep the
  inner parts from knowing the surface *(traces to: ADR-0002; ADR-0003; FDR PD-17; SDD § 2, *What
  undoing it would take*; § 9 TO-1)*
- **QC-64:** *(restated)* Each contract `application/contracts.py` states — saving the whole state
  and the clock today — has one fake and one contract suite. The fake is written once, in one
  test-support module under `tests/`, in the form `<CORE>/doctrine/engineering/languages/python/testing.md`
  § Rules states (the hand-written fakes "live in a test-support module such as `tests/fakes.py`"),
  and no other module under `tests/`, `tests/e2e/` included, defines a class that stands in for a
  contract. A test that needs behaviour the fake lacks adds it to the fake, with that behaviour's
  case in the suite. The suite states the contract's behaviour once, against the contract alone,
  and runs twice: handed the real implementation and handed the fake. Both runs are layer 2. This
  entry reaches only the contracts `application/contracts.py` states, and no third-party library
  the end-to-end harness drives: a stand-in for a Selenium or Playwright object is QC-90's.
  — *verified by:* the contract suites, at layer 2 in `pytest tests/`, where a fake that fails its
  suite fails the run; and layer 6, tracker17's walk as copied, `tests/architecture/test_contract_fakes.py`,
  which reads the method names off the `Protocol` classes in `application/contracts.py` — `save`
  and `now` today — and fails when it reads none. It fails on a class outside the test-support
  module that defines one of those methods; on a class outside it whose base is a class that
  module defines; on a missing test-support module; on a contract with no fake in it; and on a
  contract with no suite run against both the real implementation and the fake. As read on
  2026-11-24, the copy holds `tests/fakes.py` with `FakeSaver` and `FakeClock`, the suites
  `tests/integration/test_saver_contract.py` and `tests/integration/test_clock_contract.py`, and
  the walk; this document ran none of them, and tracker17's measured results are tracker17's. The
  sentence on what the entry reaches has no check of its own, because it narrows the entry and
  forbids nothing: the walk already reads only the `Protocol` classes of `application/contracts.py`
  *(traces to: tracker17's QC-64 at version 33, carried by ADR-0001;
  `<CORE>/doctrine/engineering/testing_doctrine.md` § A fake is verified against its port's
  contract; `languages/python/testing.md` § Rules; QC-90;
  `products/tracker18/docs/trail/architecture/cycle-25.md` § 3.1, a stand-in's answer, not the owner's)*
- **QC-74:** The browser drivers are replaceable. The harness puts Selenium and Playwright behind
  one port of its own, with one adapter module for each, and replacing either library touches its
  adapter and nothing above it. Replacing a browser's image or its build definition, the base an
  image is built from, or the way the harness starts a browser from the container runtime touches
  the end-to-end harness under `tests/e2e/` and the two image build definitions only. No test above
  the harness names a Selenium or Playwright type, an image or the container runtime outside the
  harness's own fixtures.
  — *verified by:* review at `development-design` when a change touches `tests/e2e/`'s harness. No
  test can exercise a swap that has not happened *(traces to: ADR-0009; SDD § 2, *What undoing it
  would take*; § 4 TS-1; § 9 TO-3)*
- **QC-89:** Every leg clicks the same way through the harness's one port (QC-74): as a pointer
  press at its target, made by the leg's own library. Chrome and Firefox click through WebDriver's
  element click, and WebKit through Playwright's pointer click. No adapter and no test puts a
  dispatched event, a forced click, a key or a script that clicks in place of a pointer press, in
  any leg. A test of the keyboard sends its key through the port's key act, `press`, and is not a
  click. Setting a field's value by dispatching its `input` and `change` events clicks nothing and
  is outside this entry.
  — *verified by:* layer 6, a walk of `tests/e2e/` that fails on a Playwright `dispatch_event` call,
  a `force=True` option on a click, an adapter's `click` that calls anything but its library's
  pointer click, or a script run in the page that calls `.click()` or dispatches a pointer,
  mouse or click event; each case plants a copy to show the walk can fail. ADR-0009 is Accepted and
  its *Binds* does not list this entry; the next record that supersedes ADR-0009 does *(traces to:
  SRS § 8, its first rule; QC-74; ADR-0009 § Consequences, the departing-mark bullet; SDD Open
  Questions; `products/tracker18/docs/trail/architecture/cycle-23.md` § 3.1, a stand-in's answer, not
  the owner's)*
- **QC-90:** The harness's unit tests stand in for a Selenium or Playwright object only with a
  checked mock built from the pinned library's own class — in Python,
  `create_autospec(<class>, spec_set=True, instance=True)` — and define no class of their own in
  its place. The mock refuses a method or an argument the real class lacks, and it follows the
  class each time the pin moves (QC-39). What the library does beyond its interface is checked at
  layer 5, where every leg drives the real adapter. So each adapter's unit tests may import that
  adapter's library to build those mocks: `tests/unit/test_e2e_drivers.py`, of
  `tests/e2e/drivers.py`, may import `selenium`, and `tests/unit/test_e2e_webkit.py`, of
  `tests/e2e/webkit.py`, may import `playwright`. No other module outside `tests/e2e/` imports
  either library, `.behave/`'s `playwright` aside. Replacing a library touches its adapter and that
  adapter's unit tests, as it does today (QC-74).
  — *verified by:* layer 6, the import walk `tests/architecture/test_selenium_imports.py`, which
  fails on an import of `selenium` outside `tests/e2e/` and `tests/unit/test_e2e_drivers.py`, and
  on an import of `playwright` outside `tests/e2e/`, `.behave/` and `tests/unit/test_e2e_webkit.py`,
  each case planting a tree to show the walk can fail. As read on 2026-11-24 the walk allows
  neither unit-test module, so it changes with this entry. And a layer-6 walk that fails on a class
  in an adapter's unit tests that the adapter is handed in place of a library object. That walk
  does not exist yet, and how it tells such a class is `development-design`'s to decide, so until
  it exists this half is a review at `development-design` for a change to either unit-test module:
  no other check reads it. The entry starts unmet: as read on 2026-11-24,
  `tests/unit/test_e2e_drivers.py` defines `FakeDriver` and `FakeElement`, and
  `tests/unit/test_e2e_webkit.py` defines `FakeLocator`, `FakePage`, `FakeBrowser`,
  `FakeWebKitType`, `FakeLibrary` and `FakeEntryPoint`. Measured 2026-11-24 with the product's own
  environment, `selenium==4.53.0` and `playwright==1.65.2`: checked mocks built from `WebDriver`,
  `WebElement`, `Page`, `Locator`, `Browser`, `BrowserType` and `Playwright` build with no browser
  started, a `WebElement` mock refuses `click(1)`, and a `Page` mock refuses a method `Page` lacks
  *(traces to: `<CORE>/doctrine/engineering/testing_doctrine.md` § Below end-to-end, a test's
  double is the language's checked library mock, at version 2.13.1; QC-74; QC-39; QC-64;
  `products/tracker18/docs/trail/architecture/cycle-25.md` § 3.1, a stand-in's answer, not the owner's)*

## 2. Security

tracker17's trust boundaries B-1, the listener, B-2, the saved data at start, and B-3, typed text
shown back, carry. B-4 is restated, and B-5 is new:

- **B-4, setup** — the test dependencies, fetched once from public sources by `uv sync --locked`;
  the Chrome and Firefox images, built on the machine by one command run with the network on (FDR
  R-202), each from a base image pulled at an exact tag committed in the repository, with the
  browser from its vendor's signed Linux package repository and its driver from the vendor's own
  release, Chrome for Testing for chromedriver and geckodriver's releases for Firefox; and, where
  `.behave/` is present, its own pinned set and the browser build its browser-driving library
  installs; and the WebKit build the pinned `playwright` release bundles, fetched once into
  Playwright's browser folder by one setup command run with the network on, from Playwright's public
  source, with, on Linux, the system libraries it needs from the distribution's package manager (FDR
  R-140, R-205). uv stands where it stood in tracker17, a
  prerequisite of the suite named by no lock file, and the container runtime stands beside it as the
  end-to-end layer's prerequisite, reached during a run only through the socket QC-88 names. The base image is a declared dependency, so QC-39 fixes its tag.
  Chrome, Firefox and their drivers are not, so nothing fixes them: SRS NFR-11 asks for the current
  release. The WebKit build arrives with `playwright`, a declared dependency, so QC-39 fixes it
  through that pin. The system libraries are the operating system's, as Python is, and are not
  declared dependencies (SRS § 5.3; SDD § 4 RT-4; ADR-0009). QC-87 bounds what the image build may
  install.
- **B-5, shipped outside content** — files in the copy that the product did not write:
  `web/surface/tokens.css`, copied from the design system (QC-66), and the three type families with
  their notices (QC-70, QC-78). Each is read by the browser, never executed by the tracker.

The carried entries are QC-30 to QC-33, QC-35 to QC-38 and QC-41. QC-34, QC-39 and QC-40 are
restated, and four entries are new.

- **QC-34:** *(restated)* *(B-1, B-3)* Every response carries the page policy as a
  `Content-Security-Policy` header: `default-src 'self'; script-src 'self'; style-src 'self';
  font-src 'self'; img-src 'self'; form-action 'self'; frame-ancestors 'none'`. The one script is a
  file at the tracker's address, and nothing inline runs or styles. Every resource a page fetches is
  at the tracker's own address.
  — *verified by:* layer 3, the route test of QC-7, which reads the header of every response and
  fails on any other value; layer 5, SRS AC-11's check, which reads every resource each page fetched
  from the browser's resource timing entries in the network-off run and fails on one outside the
  tracker's address (SDD § 4 TS-7) *(traces to: ADR-0003; SDD § 4 SEC-3, TS-7; SRS NFR-4, NFR-5,
  FR-60, AC-11)*
- **QC-75:** *(B-1)* `web` serves a file only from inside `web/surface/`, and only one the surface
  holds. A request under `/surface/` whose path holds a `..` segment, encoded or not, an absolute
  path, a backslash, or a name the directory does not hold, is answered 404, and nothing outside
  `web/surface/` is read. The served path is resolved and checked to lie under `web/surface/` before
  the file is opened.
  — *verified by:* layer 3, a test that sends each of those forms, `/surface/../main.py`,
  `/surface/%2e%2e/data/`, `/surface//etc/passwd` and `/surface/missing.css` among them, and fails
  on any answer but 404 or on a file opened outside `web/surface/` *(traces to: SDD § 4 SF-2; SDD § 3,
  the `web` row, "serving the surface's files at addresses under `/surface/`";
  `<CORE>/doctrine/engineering/quality_defaults.md` § Input at the boundary; see RN-4)*
- **QC-39:** *(restated)* *(B-4)* Every test dependency is declared at an exact version, and a
  committed lock file beside its manifest fixes it and everything it pulls in, in step with that
  manifest. The suite's set — pytest, ruff, mypy, `selenium` and `playwright` — is declared in `pyproject.toml`'s
  `dev` group and fixed by `uv.lock`. Where `.behave/` is present, its set is declared in
  `.behave/pyproject.toml` and fixed by `.behave/uv.lock`, outside the suite's environment (QC-1).
  Each of the two image build definitions names its base image by an exact tag, committed in the
  repository and moved only by a change. The browser and the driver each image build installs are
  not declared dependencies and are fixed by nothing. The WebKit build is fixed by the `playwright`
  pin, because each Playwright release runs one set of browser builds (B-4).
  — *verified by:* layer 6, the pins test of tracker17's QC-39, as copied, which reads each manifest
  with `tomllib` and fails on a dependency not pinned with `==`, on a missing lock file, or on a
  declared dependency its lock file does not fix at its declared version, and reads nothing over
  `.behave/` when the folder is absent; layer 6, a test that reads each image build definition and
  fails on a base named with no tag, or by `latest` or another tag its publisher moves with every
  build (`stable`, `beta`, `dev`, `nightly`), and fails when it finds no build definition; and
  `uv lock --check` from the product root, and `uv lock --check --project .behave` at the
  `development-design` review of a change to the scenario folder's manifest or lock. Whether a
  versioned tag names one build is the publisher's, so the `development-design` review of a change to
  a build definition reads the publisher's own statement of the tag *(traces to: ADR-0009; tracker17's
  ADR-0013; SDD § 4 RT-4; SRS C-8, § 5.3; `products/tracker18/docs/trail/architecture/cycle-13.md`
  § 1.1)*
- **QC-40:** *(restated)* *(B-4)* tracker17's QC-40 holds for every package either lock file of
  QC-39 fixes, with its 30-day window for a critical advisory, its rule for a version choice, its
  dated-exception path and its review moments, with the browser build that `.behave/`'s
  browser-driving library installs where that folder is present, and with the WebKit build the
  suite's pinned `playwright` installs. One clause of it does not carry:
  an audit command exists for this product, in place of tracker17's "no audit command exists for
  this product". `uv audit --locked`, typed from the product root, reads every package `uv.lock`
  fixes, and, where `.behave/` is present, `uv audit --locked --project .behave` reads every package
  `.behave/uv.lock` fixes, each against the OSV advisory database. Both use the uv that B-4 already
  names, so naming them installs nothing. Chrome and Firefox are in no lock file: they are
  installed into images built on the machine, each with its driver (ADR-0009). Their advisories are
  each vendor's security releases, and the operator meets them by running the image build again,
  which installs the vendor's current release. The WebKit build's advisories arrive with
  Playwright's releases, and a change that moves the `playwright` pin meets them. Published images would not meet them on the vendor's day:
  on 2026-11-20 Selenium's newest stable images carried Chrome 157.0.8103.38 and Firefox 159.0.1,
  three Chrome Stable updates and one Firefox release behind (ADR-0008, *Context*). The base image
  each build starts from is a declared dependency at an exact tag (QC-39), and its advisories are
  its publisher's.
  — *verified by:* the two audit commands, over the whole set each lock file fixes, run by
  `development-security` on every change, where a reported advisory is answered before its report
  passes. They are not in the suite: they need the network, which the network-off run of SRS AC-2
  and QC-76 keep out of it, and their reading moves with the advisory database when the tree has
  not. The audit reads advisories, not how long one has been open, and it reaches neither the
  browser builds Playwright installs, `.behave/`'s and the suite's, the Chrome and Firefox in the
  images, nor the base images, because no audit
  command this product has reads an image, so the rest stays a review at `development-design`, at
  tracker17's QC-40's two moments, which also reads the Chrome and Firefox release lines of the
  last end-to-end run (QC-82) against each vendor's current release, the WebKit line's Playwright
  release against Playwright's releases since, and the base image publisher's advisories for the
  tag each build definition names. A Chrome or Firefox run made on a browser that
  was not the current release does not meet SRS NFR-11, and the review says so. The package feed's
  state is tracker17's QC-40's reading for the same repository, measured 2026-10-29: down. This run
  did not measure it again. No command can measure a window *(traces to: ADR-0009; SDD § 4 RT-4;
  § 11 R-4; SRS NFR-11, § 5.3; `<CORE>/doctrine/engineering/quality_defaults.md` § Dependencies;
  `products/tracker18/docs/trail/architecture/cycle-3.md` § 3.1; see RN-13; the dated exception in
  force is RN-20)*
- **QC-76:** *(B-4)* No test fetches anything. No end-to-end run builds or pulls an image or
  fetches a driver: the harness starts each browser container only from an image already in the
  container runtime, and refuses to pull one, so a leg whose image is not built fails, naming the
  build command. The WebKit leg starts only the build already in Playwright's browser folder: no
  test runs Playwright's install, so a leg whose build is not there fails, naming the install
  command (QC-82). No test imports `tests/e2e/fetch_drivers.py` while that file remains.
  — *verified by:* layer 6, a walk of `tests/e2e/` that fails when the harness module that starts a
  browser container names no refusal to pull, on any call in `tests/e2e/` that builds an image or
  runs `playwright install`, and on an import of
  `tests/e2e/fetch_drivers.py` from any test; and the network-off run of SRS AC-2, in which a test
  that fetched, built or pulled would fail *(traces to: ADR-0009; SDD § 4 RT-4, TS-1; SDD RN-4,
  RN-33; SRS NFR-11, § 5.3, AC-2; FDR R-208; see RN-26, RN-35)*
- **QC-86:** *(B-1)* The end-to-end layer reaches the tracker as an operator's browser does. Every
  page a leg opens is addressed at `127.0.0.1` and the port of the tracker under test. That tracker
  is started by `main` with the listener and the request check it ships with, and no test hands
  `main` or `web` another host, a second listener or a request check of its own to make the tracker
  reachable from a container.
  — *verified by:* layer 6, a walk of `tests/e2e/` that fails on a page address whose host is not
  `127.0.0.1`, and on a host, a listener or a request check handed to `main` or `web` from a test;
  and layer 5 itself, where QC-31's refusal fails every page of a leg that opened the tracker by
  another name *(traces to: ADR-0009; tracker17's QC-30 and QC-31; SDD § 4 RT-5, SEC-2; SRS NFR-4,
  AC-10)*
- **QC-87:** *(B-4)* The image build installs only what its vendor signed and matched. Each build
  installs its browser from the vendor's signed Linux package repository, with the package's
  signature verified, and its driver from the vendor's own release for that browser: Chrome for
  Testing's chromedriver of the Chrome release installed, and the geckodriver release that supports
  the Firefox installed. A build that cannot verify a signature, or cannot pair the browser with a
  matching driver, fails and leaves the image it would have replaced as it was. The build is run by
  the one setup command FDR R-202 names, and by no test.
  — *verified by:* layer 6, a test that reads each image build definition and fails on a step that
  turns a signature or certificate check off (`--allow-unauthenticated`, `[trusted=yes]`,
  `--nogpgcheck`, `--no-check-certificate`, `--insecure`, or `curl -k`), and fails when it finds no
  build definition; and a review at `development-design` of any change to a build definition or the
  build command, which reads that a mismatched driver or a failed signature fails the build and keeps
  the previous image. That half is a review because the build needs the network and the vendors' live
  repositories, which QC-76 and the network-off run of SRS AC-2 keep out of the suite. A run on a
  mismatched pair still fails its leg at layer 5, where the driver refuses the session (QC-82)
  *(traces to: ADR-0009; SDD § 4 RT-4; FDR R-202; SRS § 5.3, C-2;
  `products/tracker18/docs/trail/architecture/cycle-13.md` § 1.1)*
- **QC-88:** *(B-4)* The end-to-end layer reaches the container runtime through one socket, and never
  through the home. Every request the harness makes of the runtime goes to the socket that
  `DOCKER_HOST` names, or, when `DOCKER_HOST` is not set, to `/var/run/docker.sock`. No file under
  `tests/e2e/` names a path under the home, looks the home up, reads a runtime client's settings
  (Docker's `config.json` and contexts, Podman's `containers.conf` and machine connections), or starts
  the `podman` client, which finds its machine through the home and not through `DOCKER_HOST`. A leg
  that finds no socket there, is refused by it, or gets no answer fails and does not skip, naming
  `DOCKER_HOST`, and naming the instructions' step for making a socket once the instructions carry it
  (RN-27).
  — *verified by:* layer 6, a walk of `tests/e2e/` that fails on a socket path other than
  `DOCKER_HOST`'s value and `/var/run/docker.sock`, on `DOCKER_CONTEXT`, `DOCKER_CONFIG` or
  `CONTAINER_HOST`, on a runtime client's settings named by `.docker`, `config.json` or
  `containers.conf`, and on a start of `podman`; the commit-time isolation check
  `<CORE>/tools/check_test_isolation.py`, which refuses a test file it matches that names the home
  folder or looks it up; and a test of the harness, run under pytest's own `pytester`, that points
  `DOCKER_HOST` at a path in its own temporary folder where nothing listens, and fails unless the
  Chrome and Firefox legs fail with a message naming `DOCKER_HOST` *(traces to: ADR-0009;
  `products/tracker18/docs/trail/architecture/cycle-14.md` § 1.2;
  `<CORE>/doctrine/engineering/testing_doctrine.md` § *A test reads nothing of the machine it runs
  on*; `<CORE>/tools/empty_home.py` version 1.2.0; SDD § 4 TS-1; FDR R-204; see RN-27)*

## 3. Authentication & access control

**Identity and authorization — not applicable, as tracker17's NFDR § 3 declares it, and for the same
boundary.** One operator, on the machine the tracker runs on, and no part adds a user, a role or a
login; tracker18 has no sign-in screen (FDR R-146; SRS FR-46). The tracker answers only its loopback
address, `127.0.0.1:8018` (SDD § 4 RT-5; QC-30). tracker17's paragraph on what the loopback boundary
does not cover carries. **What would change it:** a listener on any other address, or a second
operator, each a change to SRS C-1 and NFR-7 first.

**Privilege — binds.** tracker17's QC-42 to QC-45 carry, and the script's reach is new.

- **QC-77:** `motion.js` reaches nothing outside the page it runs in. It makes no request and stores
  nothing: it never names `fetch`, `XMLHttpRequest`, `WebSocket`, `EventSource`, `sendBeacon`,
  `localStorage`, `sessionStorage`, `indexedDB`, `caches`, `document.cookie`, `navigator.serviceWorker`
  or `window.open`, and never assigns `location`.
  — *verified by:* layer 6, a walk of `motion.js` that fails on each name; and QC-34's policy, under
  which a request to another address is refused by the browser *(traces to: ADR-0003; SDD § 4 MO-3,
  EX-2; `<CORE>/doctrine/engineering/quality_defaults.md` § Capability)*

## 4. Privacy, data retention & compliance

tracker18 holds what tracker17 holds, the names the operator types and the work they enter, plus two
display choices that say nothing about any person, on the machine only, until the operator deletes
the saved data (PRD § Data & Privacy; SRS NFR-6, DR-7). No regulation is named. tracker17's QC-47
carries. QC-46 is restated, and two entries are new: one licence obligation the copy must hold at
release, and the instance's limits on every screen.

- **QC-46:** *(restated)* The saved data holds the fields SRS DR-1 to DR-5 and DR-7 describe, the two
  identity counters (tracker17's ADR-0008), and nothing else — no other fact about any person, and no
  record of requests, addresses or usage.
  — *verified by:* layer 2, tracker17's QC-46 test, as copied, with the theme pick and the motion
  setting added to the set it allows; the owner's inspection after the AC-1 run-through (SRS AC-17);
  a review at `development-design` for any change that adds a saved field *(traces to: ADR-0006; SRS
  NFR-6, DR-7, AC-17; SDD § 3, *What the system holds*)*
- **QC-78:** Each family's directory under `web/surface/fonts/` holds its font files, the family's
  copyright notice and its `OFL.txt`, and `web/surface/fonts/README.md` names the three families and
  where each notice sits.
  — *verified by:* layer 6, a test that lists `web/surface/fonts/` and fails on a family directory
  with no `OFL.txt`, no notice file or no font file, or on a missing `README.md`; and the owner's
  inspection of the copy (SRS AC-24) *(traces to: SDD § 4 FT-1, TS-3; SRS FR-61, AC-24)*
- **QC-79:** The surface's four promises and the instance's limits are checked on every screen UXD
  § 6 names, UX-S3 to UX-S10, in every browser, in both themes, with reduced motion off and on. On
  each, once every effect has ended: each task carries its status word and each overdue task
  "Overdue"; every declared font face reports loaded, every element with text has a shipped family
  first in its computed stack, and every character the tracker wrote is one those families carry;
  every fetched resource is at the tracker's address; and QC-83's stillness holds. A change that adds
  a screen adds it to the routine.
  — *verified by:* layer 5, SDD § 4 TS-7's routine (SRS AC-23, AC-25, AC-27, AC-28, AC-11); the
  limits no machine can decide are the owner's inspection, in each of the three supported browsers where the
  result depends on how the page is drawn and in any one where it cannot (SRS § 8's third rule,
  AC-32), because whether text over a moving effect keeps its contrast at every moment, or whether
  focus stays visible beside a tilted slab at 400% zoom, is a judgement no check can make (SDD § 11
  R-7) *(traces to: ADR-0009; SDD § 4 TS-7, FT-2, EX-15 to EX-21; SDD RN-12; SRS NFR-15, FR-47, FR-62,
  AC-32; FDR R-198)*

## 5. Performance & capacity

QC-48 is restated: tracker17's obligation and its timed run carry, and where the run is made moves.
One page in the browser is new. No test the suite runs asserts a speed, so both speed bars are
measured once, at `development-implementation`, on the owner's machine. No smoothness bar, such as a
frame rate, is an obligation: whether the effects show the design is the owner's call (SRS RN-14,
AC-33; FDR OOS-23).

- **QC-48:** *(restated)* With 1,000 tasks across all projects and 20 comments on every task, at
  ordinary text lengths, every action SRS NFR-1 lists shows its result within 1 second on the owner's
  machine, the two display choices included. The timed run, `python3 tests/timed_run.py`, measures
  it. It states the lengths it uses, marks every submission `same-origin` (QC-32), and fails when a
  timed action is refused or fails, so it times only actions that happened. A change that adds a
  listed action adds it to the run. Capacity beyond that volume is not an obligation: one operator is
  the only scale (SRS NFR-7). **The measurement runs once, at `development-implementation`, on the
  owner's machine, and in no gate the project card's `Test command:` runs.** No test the suite runs
  asserts a speed: none calls the harness's `main`, or one of its measurements, with the machine's
  clock as its timer, and none fails because an action of the tracker took longer than a bar. The
  suite's tests of the harness hand it a timer of their own and check what does not depend on how
  fast the machine is that day: its verdict, its report and its refusals. A bound on how long a test
  waits for something to happen, such as a tracker's first line or a page's answer, is not a speed
  bar, and this entry does not reach it.
  — *verified by:* `python3 tests/timed_run.py` exits 0, run at `development-implementation` on the
  owner's machine. It is kept out of the suite because its reading moves with the machine's load when
  the tree has not, and on a loaded machine it failed seals of finished changes with nothing wrong in
  their code. And layer 6, a walk of every module under `tests/` but `tests/timed_run.py` that fails
  on a call of the harness's `main`, or of one of its `measure_` or `timed_` functions, that hands in
  no timer, because some of those functions default `timer` to `time.perf_counter` and the rest
  take it with no default, so such a call either reads the machine's clock through the harness or
  fails, and neither belongs in the suite. The walk is `tests/architecture/test_harness_timers.py`, and
  no test the suite runs calls the harness with no timer. That no other test fails on a duration is a review at `development-design` for a change that
  adds a test reading the clock, because a scanner cannot tell a bar on the tracker's speed from a
  bound on a wait *(traces to: SRS NFR-1, NFR-7, AC-15; SDD § 4 TS-5, SEC-2; SDD § 6, each slice's
  `python3 tests/timed_run.py` line; `products/tracker18/docs/trail/architecture/cycle-15.md` § 3.1;
  `products/tracker18/docs/trail/architecture/cycle-18.md` § 3.1;
  `products/tracker18/docs/trail/architecture/cycle-19.md` § 3.1; see RN-28, RN-31, RN-32)*

- **QC-80:** With 1,000 tasks in one project and 20 comments on every task, its Tasks view, a board
  of 1,000 slabs on the 3D stage, fires its load event within 1 second of the navigation's start, in
  each of the end-to-end layer's three legs (ADR-0009). Like QC-48's, this measurement runs once,
  at `development-implementation`, on the owner's machine, and in no gate the project card's
  `Test command:` runs, so the card's end-to-end run does not collect its test.
  — *verified by:* layer 5, the end-to-end test `first-board`'s bar names, which reads the browser's
  navigation timing, run at `development-implementation` on the owner's machine and kept out of the
  suite for QC-48's reason. How the card's run leaves it out is `development-design`'s. It lands
  in the change that writes this test, never after it, because the card's end-to-end run, already
  in the card, would otherwise run the measurement at that change's seal. `development-design`'s
  review of that change checks it, because no check can see an exclusion that has not been written
  yet *(traces to: ADR-0009; SDD § 6 S-1, the command half; § 11 R-3; SDD RN-16; SRS NFR-1, AC-15;
  `products/tracker18/docs/trail/architecture/cycle-15.md` § 3.1;
  `products/tracker18/docs/trail/architecture/cycle-16.md` § 2.1;
  `products/tracker18/docs/trail/architecture/cycle-20.md` § 3.4; see RN-28, RN-29, RN-33)*

## 6. Availability & reliability

tracker17's QC-49 to QC-54 carry. A display choice is an action like any other, so a failed save
leaves it as it was (QC-49), and a broken display choice is one more kind of break the start refuses
whole (QC-51; SRS DR-8). The page for unreadable saved data has one new clause.

- **QC-81:** With saved data that cannot be read, or that breaks a rule of SRS DR-6 or DR-8, the one
  page carries no `data-theme`, no `data-motion`, no pause control and no theme control, even when a
  pick and a pause were saved before the break, and nothing on it is still moving five seconds after
  it opened.
  — *verified by:* layer 3 and layer 4, SRS AC-7's tests, one per kind of break DR-6 and DR-8 name,
  each with a pick opposite to the machine's setting and a pause saved first, asserting the page's
  root and controls and the saved data's bytes; layer 5, QC-79's stillness check on UX-S9 *(traces
  to: ADR-0006; SDD § 4 DC-4; SRS FR-63, DR-8, AC-7; FDR R-193 to R-197)*

## 7. Observability & monitoring

tracker17's QC-55 to QC-58 carry: the console the tracker was started from is the only place a
failure shows outside a page. The end-to-end layer's own failures are new: a missing browser must
show, and so must the release a pass was made on.

- **QC-82:** A leg whose browser cannot start fails and does not skip, on every machine: for
  Chrome or Firefox, no container runtime or an image not built; for WebKit, its build not in
  Playwright's browser folder, where the failure names the install command, the folder the leg
  looked in and the setting that chose it. A browser whose start press does not reach the button it was
  aimed at has not started either. When the harness starts a leg, it presses one button on a bare page through
  the port (QC-89), in every leg alike, so no leg is singled out. When that press misses, the leg
  fails and does not skip, and the failure names the fault, the version the browser reports and, for
  WebKit, the library's release, once, in place of every clicking case failing at its first click.
  The harness may launch the browser again before it fails the leg, up to a fixed number of launches
  set in the harness; it never runs a test again. The leg's line prints the number of launches, and
  which line that is follows from how the leg ended: a browser that started prints it on its release
  line, every time, 1 included; a browser whose start press missed on every launch prints it on its
  failure line, beside the fault, the version and, for WebKit, the library's release; a browser that
  failed before any launch, with no container runtime, an image not built or no build, made none and
  prints no count. No leg is dropped because of the machine it runs on. Every end-to-end run prints
  one line per leg naming what it drove: for Chrome and Firefox the release, read from the driver; for WebKit the version the build
  reports through the library, with the library's pinned release. This entry sets what each line
  names; its words are CONTENT's, *The end-to-end run's lines*.
  — *verified by:* layer 6, a walk of `tests/e2e/` that fails on a `skip`, `skipif` or `xfail` marker
  or call keyed to a browser or a leg, with no exception, and on a marker, option or plugin that runs
  a test again; and a test of the harness, run under pytest's own `pytester`, that fails when a run's
  summary lacks a line for any of the three legs, a WebKit line lacks the library's release, a
  started leg's release line lacks its number of launches, a leg whose start press missed on every
  launch has a failure line that lacks its number of launches, a leg that failed before any launch
  prints a count, or a leg whose start press misses skips, passes, or fails without naming the
  fault; it reads the count from those two lines only *(traces to: ADR-0009; SDD § 4 RT-4, TS-1;
  § 11 R-6, R-12; SRS NFR-11, AC-2; FDR R-208; § 9, *The WebKit leg rests on its build delivering a pointer press to the point it was aimed
  at*, a fact
  ADR-0009's *Dependence* does not name, measured false on some runs on 2026-11-23;
  `products/tracker18/docs/trail/architecture/cycle-23.md` § 3.1, a stand-in's answer, not the
  owner's; `products/tracker18/docs/trail/architecture/cycle-24.md` § 3.1, a stand-in's answer, not
  the owner's; `products/tracker18/docs/trail/architecture/cycle-25.md` § 2.1, a stand-in's answer, not the owner's; CONTENT, *The
  end-to-end run's lines*, at version 5, and its line for a browser whose first pointer press
  missed the button it was aimed at, at version 6)*

## 8. Operational constraints

The execution context — headless, the suite command — is `system/projects/tracker18/project.md`'s.
The start command, the address and the setup steps are behaviour (FDR R-132 to R-142, R-200,
R-202, R-203). tracker17's QC-59 to QC-62 carry: the Python floor declared and run, no operating-system
check, and the Ruff and mypy gates.

**The gate environment needs no entry here.** The repository that holds tracker18 tracks no CI
configuration, so by `<CORE>/doctrine/engineering/languages/README.md` § Gate environment defaults
the product's gates run on the owner's Mac, and the product owes no environment decision. § 8 records
none (see RN-5).

## 9. Test strategy

The layer set is **not defined here** — it is `<CORE>/doctrine/engineering/testing_doctrine.md`, and
this table is one project's realization of it. Tooling and paths come from that doctrine's language
overlay (`testing_python.md` for Python; a product in another language records its own tools here). If
this table and the doctrine disagree on the layers, this table is the copy and is wrong.

SDD § 4 TS-1 names three layers — unit, integration and end-to-end — and the table places what it
names on the doctrine's seven.

| Level | Scope | Tool | Where it lives |
|---|---|---|---|
| 1 — Unit | `domain`, `domain/display.py` included: every rule, with no file and no clock; QC-30's address check; QC-66's token comparison | pytest | `tests/`, one module per feature word |
| 2 — Integration | `persistence` against real files in a test's own directory: AC-7, with DR-8's breaks, AC-9, AC-16, the restart tests; each contract's suite, handed the real implementation and the fake (QC-64) | pytest with `tmp_path` | `tests/` |
| 3 — Application | `web` with `application` and `domain` in one process with no socket, the clock and the saver handed in: refusals, the request check, the page policy, the route test, the two display-choice actions, and serving `/surface/` (QC-75) | pytest | `tests/` |
| 4 — UI | the page `web` builds for a given state: escaping, `maxlength`, `autofocus`, the root's attributes and the controls' strings (QC-85), the page's structure (QC-67, QC-69), the unreadable-data page (QC-81) — asserted in the same in-process tests as layer 3 | pytest | `tests/` |
| 5 — End-to-End | a tracker started by `main` on its own location and port, driven in Chrome and Firefox through WebDriver, each from an image built on the machine at setup and started through the machine's container runtime, and in headless WebKit through Playwright, from the build its pinned release bundles, on every machine (ADR-0009); TS-7's routine on every screen; everything `motion.js` and the view transitions do | pytest with `selenium` and `playwright`, pinned (SDD § 4 RT-4), a container runtime, and the WebKit build in Playwright's browser folder | `tests/e2e/` |
| 6 — Architecture | the import graph and the reach checks of §§ 1–3 and § 8, and the walks over `tracker18.css`, `motion.js` and `web/surface/` | pytest | `tests/architecture/` |
| 7 — Specification | feature scenarios in the BDD style, through the browser way in (below) | Behave | `.behave/features/` |

- **Layer 3 and layer 4 are both present**, for the reason tracker17's NFDR § 9 gives: the in-process
  tests enter inside the listener, and their assertions on built pages are layer 4's scope.
- **The script has no layer 1 to 4 of its own.** `motion.js` is a browser script, and the
  JavaScript packet's runtime is Node with no browser runtime in scope
  (`<CORE>/doctrine/engineering/languages/javascript/toolchain.md` § Runtime), so a `node:test` case
  cannot reach what it does in a page. Its behaviour is checked at layer 5 in the three legs that
  run it, and its rules at layer 6 (QC-71, QC-73, QC-77). The packet's layer 4 asks a product with a
  UI to name its component-test tool here: tracker18's component is the page, which Python builds
  and layer 4 tests in pytest, and none is named for JavaScript. The packet's two gates, `node --check`
  and `node --test`, are not installed (ADR-0003; see RN-10). A `motion.js` that does not parse
  leaves every page whole, so most tests still pass: what fails is QC-84's departing-mark test, the
  one test that relies on the script in every browser. It reports a missing mark, not a line number.
  Under the gate, the Chrome and Firefox legs reach the container runtime through the socket QC-88
  names, which the gate tool's empty home leaves in reach (the second layer-5 bullet below). The
  card's `Test command:` runs `pytest tests/e2e/` under that empty home (§ 10). On 2026-11-22, on
  the owner's Mac, the card's whole `Test command:` run through the gate tool passed the Chrome and
  Firefox legs of `test_the_first_page_opens`, so those two legs run green there. That run's third
  leg was the released Safari, which has since left the layer (ADR-0009), and its Safari failure is
  the second layer-5 bullet's to record. The WebKit leg in its place is not measured under the gate
  by any run this document records. As read on 2026-11-23, `tests/e2e/webkit.py` is the WebKit
  adapter, and the runs of the WebKit cases measured that day are the *pointer press* bullet's
  record, which does not say whether any ran under the gate tool. Whether a leg catches a `motion.js` parse error is not measured either, because
  `web/surface/` holds no `motion.js` yet and QC-84's departing-mark test, the one test that would
  catch it, is not written yet. The smoke test opens the first page and reads the release, and
  relies on no script.
- **Layers 6 and 7 are QA-owned.** Layer 7 has a producer and a gate once the project card reads
  `**Behave:** behave`, which the line below makes it owe. The chain's QA step writes and commits a
  change's scenarios under `.behave/` for every change whose spec reads `**Behaviour:** changing`,
  and the close runs every scenario under `.behave/`, with `uv run --locked behave`, before the
  change's seal. It stops the change on any status but `passed`, on a report naming no scenario, and
  on no report at all (`<CORE>/doctrine/flow/development_flow.md`, Stage 1a and the close). A Behave
  pass therefore gates every seal, and still says nothing about the end-to-end browser bar, which only
  layer 5 holds. QA's step writes no layer 6: layer 6 is written as plain pytest under
  `tests/architecture/` with the change that first builds what it checks, and every walk fails when
  the directory or file it reads holds nothing. SRS § 8's criteria are verified by the tests SDD § 6's slices name at layers 1 to 5, and by
  the owner's run-throughs and inspections for AC-1, AC-5, AC-17, AC-22, AC-24, AC-30, AC-32 and
  AC-33.
- **Layer 5 runs on fewer systems than the rest.** It runs where a container runtime runs Linux
  images for the machine's own architecture, amd64 or arm64, with the Chrome and Firefox images
  built, and where the pinned `playwright` runs WebKit, with its build in Playwright's browser
  folder. That second list is the pin's and moves only when the pin does. For `playwright==1.65.2`,
  as read on 2026-11-23, it was macOS 14 or later, and Debian 12 or 13 or Ubuntu 22.04, 24.04 or
  26.04 on x86-64 or arm64. No leg depends on the machine being a Mac (ADR-0009). Edge is in no leg
  (ADR-0008). Where no container runtime runs, the tracker and `uv run pytest tests/` still run, and
  `uv run pytest tests/e2e/` fails the Chrome and Firefox legs; where the WebKit build is not in the
  folder, it fails the WebKit leg (QC-82). On Linux the WebKit build needs system libraries, which
  `uv run playwright install --with-deps webkit` installs with administrator rights (FDR R-205). SDD
  § 4 RT-4 states the same bounds. Layers 1 to 4 and 6 need no browser, no container runtime and no
  administrator rights.
- **A test that drives a browser runs once in each leg, and a test that drives no browser runs
  once.** In SRS § 8's words, as SDD § 4 TS-1 puts them at version 9: every test that drives a
  browser runs once in Chrome, once in Firefox and once in WebKit, and a test that drives no browser
  runs once. The mechanism is the harness's `browser` fixture in `tests/e2e/conftest.py`, which is
  session-scoped and takes one parameter per leg: a test that asks for it is collected once per leg,
  and a test that does not is collected once with no browser id. ADR-0009 § Decision's "every test
  runs once in each" was true on the day it was accepted, before the tests that drive no browser were
  added, and stays as the record of what was decided then; the next record that supersedes ADR-0009
  states this sentence *(traces to: SRS § 8, its first rule; SDD § 4 TS-1;
  `products/tracker18/docs/trail/architecture/cycle-23.md` § 3.2, a stand-in's answer, not the
  owner's)*.
- **The WebKit leg rests on its build delivering a pointer press to the point it was aimed at in a
  headless window.** ADR-0009's *Dependence* names what the leg takes from Playwright and does not name this.
  ADR-0009 is Accepted, so the fact is stated here and in QC-82's trace, and the next record that
  supersedes ADR-0009 states it too. On 2026-11-23, on the owner's Mac (macOS 26.6.2), it was
  measured false on some runs of WebKit 27.2, the build `playwright==1.65.2` installs: the page's
  window reported `screenX` and `screenY` of `-10000`, a press sent at (60, 60) reached the page at
  about (-1141, 1159), on the `html` element, and every case that clicks failed at its first click.
  A bare page with one button and no harness code failed the same way. The fault was present in
  three of five runs that day and absent in two, and absent in two later runs. A keyboard Enter and a
  dispatched click reached the button, and QC-89 keeps either from standing in for the press. These
  readings are the PM's, from the item it raised
  (`products/tracker18/docs/trail/architecture/cycle-23.md` § 3.1); this document did not re-run
  them. The pin stays at `playwright==1.65.2`, the newest release on PyPI as the stand-in read it on 2026-11-23:
  no later build exists to move to, and no earlier one is measured to be free of the fault. ADR-0009
  already lets a change move the pin, and the change that measures a release delivering the press
  moves it. While the fault is present on every launch, the WebKit leg fails, as QC-82 says, and that
  failure is correct, because SRS AC-2 needs the leg to pass.
- **Layer 5 reads the machine in two ways.** The WebKit leg reads Playwright's browser folder under
  the home. The pinned rule reads that folder as toolchain, on a ground of its own apart from the
  end-to-end exception, and the gate tool's empty home carries it across by setting
  `PLAYWRIGHT_BROWSERS_PATH` to where it resolves (`testing_doctrine.md` version 2.12.0, § *A test
  reads nothing of the machine it runs on*, its last two paragraphs; `<CORE>/tools/empty_home.py`
  version 1.2.0; ADR-0009). Until 2026-11-23 the third leg drove the Mac's own Safari, a browser
  installed on the machine, which the owner accepted as the end-to-end layer's exception
  (`products/tracker18/docs/trail/architecture/cycle-2.md` § 1.1). The Safari readings below are the
  record of those runs. The Chrome and Firefox legs start their browsers from images through the machine's
  container runtime, which they reach only through the socket QC-88 names. The owner widened the
  exception to cover that (`products/tracker18/docs/trail/architecture/cycle-14.md` § 1.2; ADR-0008,
  *Consequences*). The widening is shared core's to write, and version 2.12.0 of the rule, the one the
  pinned core carries on 2026-11-20, does not state it yet, so until it does these two legs rest on
  the owner's answer and not on the rule's text. The gate tool's empty home needs no change: it sets
  the home and drops the `XDG_*` folders, and passes `DOCKER_HOST` through as it stands. The image
  build is not part of it: it runs at setup, outside the suite, with the operator's own runtime client
  and home (ADR-0008, *Consequences*).
  Measured on 2026-11-20 on the owner's Mac, with an empty home and no runtime client, a request to
  `/var/run/docker.sock` was answered by Podman Engine 6.1.3. That socket links to the Podman
  machine's socket under the home folder, which is why the widened exception has to cover a socket
  the test names outside the home, not one that lies outside it (ADR-0008, *Consequences*). On
  2026-11-22, on the owner's Mac, the card's whole `Test command:` run through the gate tool ran
  the end-to-end layer: the Chrome and Firefox legs passed and printed
  `Chrome release: 158.0.8127.36` and `Firefox release: 160.0.1`, and Safari's leg failed and did
  not skip, because Safari's remote automation was off on that Mac at the time, so the run exited 1
  on that leg alone (QC-82, as it read then). pytest reported Safari's case as an error in the fixture that starts
  the browser, not as a failed assertion. That run did not record whether `DOCKER_HOST` was set, so
  it says nothing about which socket answered. Later on 2026-11-22 the setting was on, and two runs
  outside the gate tool, each in a disposable clone of the repository that holds the product, passed
  Safari's leg and printed `Safari release: 26.6.2`: the card's whole `Test command:` at commit
  `f49cea3d`, whose end-to-end run gave 3 passed with a release line for each of Chrome, Firefox and
  Safari, and exited 0; and Safari's leg alone at commit `b32cdce3`. Whether Safari's leg passed
  under the gate tool's empty home was never measured before the leg left the layer. On Linux with
  rootless Podman the socket sits under `XDG_RUNTIME_DIR`, which the empty home drops, so the
  operator sets `DOCKER_HOST` there. The driver
  cache under the home folder's `.cache/selenium`, which the owner chose that the empty home carry
  (`<CORE>/tools/empty_home.py` version 1.2.0 sets `SE_CACHE_PATH`), holds no Chrome or Firefox
  driver once `tests/e2e/fetch_drivers.py` goes, and no leg uses macOS's own Safari driver once the
  Safari leg goes. The gap that
  core change closed is the finding
  `docs/findings/2026-11-17_the-empty-home-carries-no-selenium-driver-cache.md`.
- **The fresh-clone test uses the machine's own tools, because it is not a unit test.**
  `tests/integration/test_fresh_clone.py` is a layer-2 test that `pytest tests/` runs. It checks SRS
  FR-4 and C-7: that the README's commands, typed in a fresh clone, start the tracker with nothing the
  reader was not told to install. It builds the repository it clones in a folder of the run's own,
  from the product's files on disk. `_clone` lists the product's files with `git ls-files`, which
  reads the index. It copies each listed file that is on disk, skips the listed files missing on
  disk, and keeps the product at `products/tracker18/`, because the README's second command and the
  first-line check both read that path. It then makes that folder a repository and clones it. So a
  run checks the edit in hand for a tracked file that was edited or deleted. A file that is new on
  disk and was never staged is not in the index's listing, so it is not copied, and the test checks
  it only once it is staged. It runs the
  README's commands through `/bin/sh` in an environment it builds. `HOME` is an empty folder the test
  makes. `PATH` is a folder the test makes, holding one `python3` link, followed by whichever of
  `/usr/bin`, `/bin`, `/usr/sbin` and `/sbin` exist, so uv is out of reach. The tracker it starts
  answers at the fixed address `127.0.0.1:8018`. The test reads one thing of the machine: the
  system's own tools, `git`, `/bin/sh` and the system's command folders. **The
  test keeps the real tools.** The owner ruled that
  this is not a unit test, and that a test which must use an outside resource sits above layer 1,
  where real resources belong; mocking `git` is not the answer
  (`products/tracker18/docs/trail/architecture/cycle-6.md` § 2.1; RN-18). Real processes belong to
  layer 2 and layer 5 (`testing_doctrine.md` § *A unit test hands its unit fakes and touches nothing
  real*), and this test is layer 2, so its use of the tools is recorded as what its layer allows, not
  as an exception to a unit rule. It covers the whole file, its stand-in cases included, which start
  `git` and `/bin/sh` too (`_stand_in_source`, and `_stand_in_run` through `run_fresh_clone`). The
  pinned core's § *A test reads nothing of the machine it runs on* still says it holds on every
  layer and that a test fakes the system's own tools; that text is shared core's, and the finding
  `docs/findings/2026-11-18_the-machine-rule-binds-every-layer-where-the-owner-reads-real-resources-above-layer-1.md`
  records the gap. **The history read and the saved-tasks read were turned down, and both are out of
  the test** (`products/tracker18/docs/trail/architecture/cycle-5.md` § 2.2; RN-17;
  `products/tracker18/docs/trail/architecture/cycle-9.md` § 3.1; RN-22); neither needed an exception
  to come out. The test builds its copy from the index's listing, less the listed files missing on
  disk, the first of the two ways version 8 of this document left to the delivery tier, and reads no
  commit of the repository's history (`products/tracker18/docs/trail/architecture/cycle-8.md` § 3.1;
  RN-21). It reads none of the files under the product's `data/` folder: the delivery tier dropped
  its before-and-after comparison of them. The comparison could go because four tests already fail
  when a run would write into the operator's saved tasks:
  `test_the_first_line_check_refuses_a_location_outside_the_clone` and
  `test_the_page_check_refuses_a_page_that_is_not_the_first_run_page` in
  `tests/integration/test_fresh_clone.py`, `test_default_location_is_the_product_data_directory` in
  `tests/integration/test_saved_data.py`, and
  `test_default_location_and_clock_are_reached_only_where_the_clauses_allow` in
  `tests/architecture/test_reach.py`. The test fails, and does not
  skip, in three cases. Without `git`
  or a Git repository, a copy unpacked from `git archive` among them, it fails: `_clone` runs
  `git ls-files` with `check=True`, and those are QC-47's carried prerequisite. Without `/bin/sh` it
  fails, because the commands cannot start; a
  command folder that does not exist is left off `PATH`, and the test fails if the README's commands
  then need what only that folder held. It checks the address before it
  makes anything, and fails when anything already answers there, the operator's own tracker18 left
  running or a second suite run at the same time included. That failure says the address is taken,
  not that the README is wrong. The test verifies no QC, so § 10 gives it no row.
- **The Behave README scenarios' copy is held to the same rule.** The scenarios under
  `.behave/features/` that type the README's commands make their copy in
  `.behave/features/readme_copy.py`. `testing_doctrine.md` § *A test reads nothing of the machine it
  runs on* holds on every layer and names a commit of the repository's history among the forbidden
  reads. Its one exception, the end-to-end layer's installed browsers, reaches neither layer 7 nor
  history, and keeping the commit would be an exception only the owner grants, which nothing here
  asks for (`products/tracker18/docs/trail/architecture/cycle-8.md` § 3.2; RN-21). So the copy is
  built from the files on disk, not cloned from the checkout's commit, the way the fresh-clone
  test builds its copy: the index's listing, less the listed files missing on disk, made a
  repository in the scenario's scratch folder and cloned into the directory the README's
  `git clone` would make. A file never staged is not copied. It differs from the fresh-clone test's
  copy in one way. It holds every file of the repository that holds the tracker, each at its own
  path, not tracker18's files alone, because the README's last part starts tracker17 from the top of
  the copy (`.behave/features/the_readme_runs_tracker17_beside_tracker18.feature`), and a copy
  holding only tracker18 would fail that scenario for a reason that is not the README's. On a
  checkout with nothing uncommitted, the commit and the files on disk agree, so the two ways of
  making the copy hold the same files. They differ only when the checkout holds edits, and then the
  copy built from disk checks the edit in hand. With no `git` or no repository, the copy cannot be
  built and the scenario fails, as it does now. No commit-time check would catch a read of the
  machine here: `check_test_isolation.py` reads only the files its test-file pattern matches, and
  `.behave/features/readme_copy.py` matches none of them. No entry is verified
  by the scenarios, so § 10 gives them no row.
- **Outside the layers.** `python3 tests/timed_run.py` is § 5's measurement. It runs once, at
  `development-implementation`, on the owner's machine, and the suite does not run it: the suite's
  tests of the harness hand it a timer and check its verdict, its report and its refusals (QC-48).
  The pointer test of QC-11 runs in `pytest tests/`. The two Python gates of
  `<CORE>/doctrine/engineering/languages/python/quality_gates.md` — compile and suite — apply, and
  QC-62 adds the Ruff and mypy gates, which the project card's `Test command:` runs, not the
  suite (§ 10). The shell packet's parse gate, `bash -n images/build.sh`
  (`<CORE>/doctrine/engineering/languages/shell/quality_gates.md` § The two gates), applies to the
  one shell file the way the Python compile gate applies to the Python, with no § 10 row.

The Behave line below records whether this product needs its behaviour tested with Behave. `behave`
means it does. tracker18 is a product this repository owns, with code, that a person — the operator
— uses, so the first of the owner's criteria of 2026-11-10 makes it `behave`, and its project card's
`Test command:` is not `none` (see RN-6).

**Behave:** behave

The way-in line below records how Behave reaches this product: exactly one of `command`, `server` or
`browser`, the three ways in the Behave starter ships, each described in
`<CORE>/templates/behave-starter/README.md` § *The three ways in*. tracker18's is `browser`. The
browser is its only interface (SRS § 5.1), and most of what tracker18 adds — the motion and its
pause, the themes, the fonts, a press during a travel — shows only in a page a browser runs. The
starter's browser way in drives headless Chromium through Playwright, not a released browser, so a
Behave scenario is no evidence for SRS NFR-11's browser bar, which layer 5 holds (see RN-6).
That Chromium is one more browser beside the end-to-end layer's three, and `uv.lock` does not carry it: it is installed
once on each machine with `uv run --locked playwright install chromium`, run from inside `.behave/`,
and until it is, a browser scenario fails (`<CORE>/templates/behave-starter/README.md` § *Install
the browser once*). B-4 and QC-40 already cover the build it installs.

**Behave way in:** browser

## 10. Verification map

**"Runs over" is not decoration.** The same check catches different defects at different scopes: a
secrets scan over a change's diff catches a secret being *introduced*, over the whole tree catches one
already *there*; a dependency audit is only meaningful over the whole resolved set; a path-confinement
test runs against the entry points a change touches. Two values, and a row that cannot pick one has not
decided what it is checking.

Every row's command is typed from the product root. A command that runs a test dependency is typed
through `uv run`, after the `uv sync --locked` and, for a layer-5 row, the image build of QC-87 and
the WebKit install of B-4, so a row's
`pytest tests/` reads as `uv run pytest tests/`, as SDD § 6's preamble reads a slice's. "Suite" in
the last column means the green suite that `development-implementation`,
`development-code-integrity` and the step that seals a change each end on, run with the project
card's `Test command:` through the gate tool. Read from the product root, that command runs
`pytest tests/`, then `pytest tests/e2e/` in each browser the machine can drive: Chrome and Firefox
wherever a container runtime answers, and WebKit wherever the pinned `playwright` runs, with no leg
dropped because of the machine (QC-82). Where no container runtime answers, the Chrome and Firefox
legs fail rather than drop out, and where the WebKit build is not in Playwright's folder, the WebKit
leg does (§ 9). A row whose
command is `pytest tests/e2e/` is gated by that run only as far as its layer-5 test exists. QC-80's
row is the one `pytest tests/e2e/` row the card's run does not gate: its timing test is kept out of
that run (QC-80), and the row's *Gated at* reads `development-implementation`.
"`Test command:`, ahead of the suite" means the same command at the same three steps, with the
row's command in it, typed in the product root before pytest runs, so its non-zero exit fails the
gate as a red test does. It is not a test in the suite: no test under `tests/` runs it. `product-card`
writes the card's `Test command:` from this document's gates, and until it writes a row's command
into it, nothing runs that row. A row for a carried entry is carried
with it; its command is read in tracker18's product root. The Behave scenarios of layer 7 are no
row's, because no entry here is verified by them: the close runs them before every seal, as § 9
says.

| QC | Check | Command / layer | Runs over | Gated at |
|---|---|---|---|---|
| QC-1 | top-level parts | `pytest tests/` · layer 6 | the tree | suite |
| QC-2 | composition root | `pytest tests/` · layer 6 | the tree | suite |
| QC-3 | contracts are structural | `pytest tests/` · layer 6 | the tree | suite |
| QC-4 | one error base | `pytest tests/` · layer 6 | the tree | suite |
| QC-5 | one refusal per condition | `pytest tests/` · layer 3 (AC-12) | the tree | suite |
| QC-6 | immutable entities | `pytest tests/` · layer 6 | the tree | suite |
| QC-7 | only submissions change state; `/surface/` served in both states | `pytest tests/` · layer 3 | the tree | suite |
| QC-8 | no cookie | `pytest tests/` · layers 3 and 6 | the tree | suite |
| QC-9 | lengths stated once | `pytest tests/` · layers 3, 4 and 6; `pytest tests/e2e/` · layer 5 (AC-20) | the tree | suite |
| QC-10 | identities never reissued | `pytest tests/` · layer 2 | the tree | suite |
| QC-11 | trace pointers, the surface's rows included | `pytest tests/` · pointer test | the tree | suite |
| QC-13 | `domain/` imports | `pytest tests/` · layer 6 | the tree | suite |
| QC-14 | `application/` imports | `pytest tests/` · layer 6 | the tree | suite |
| QC-15 | `persistence/` imports | `pytest tests/` · layer 6 | the tree | suite |
| QC-16 | `web/` imports | `pytest tests/` · layer 6 | the tree | suite |
| QC-17 | `main.py` imports | `pytest tests/` · layer 6 | the tree | suite |
| QC-18 | `errors.py` imports | `pytest tests/` · layer 6 | the tree | suite |
| QC-19 | no third-party at run time | `pytest tests/` · layer 6 | the tree | suite |
| QC-20 | `domain` does no I/O | `pytest tests/` · layer 6 | the tree | suite |
| QC-21 | `application` does no I/O; saves only a reported change | `pytest tests/` · layers 1, 3 and 6 | the tree | suite |
| QC-22 | rules enforced at start | `pytest tests/` · layer 2 (AC-7) | the tree | suite |
| QC-23 | `web` reach; no style or script of its own | `pytest tests/` · layers 4 and 6 | the tree | suite |
| QC-24 | `main.py` reach | `pytest tests/` · layer 6 | the tree | suite |
| QC-28 | clock handed in, no patching | `pytest tests/` · layers 1–3 (AC-13) and 6 | the tree | suite |
| QC-29 | saver handed in | `pytest tests/` · layers 2–3 (AC-9, AC-18) | the tree | suite |
| QC-30 | loopback only | `pytest tests/` · layer 1 | the tree | suite |
| QC-31 | `Host` check | `pytest tests/` · layer 3 | the tree | suite |
| QC-32 | request check by `Sec-Fetch-Site` | `pytest tests/` · layer 3 (AC-10) | the tree | suite |
| QC-33 | no framing; policy as a header | `pytest tests/` · layers 3 and 4 | the tree | suite |
| QC-34 | page policy; every fetch at the tracker's address | `pytest tests/` · layer 3; `pytest tests/e2e/` · layer 5 (AC-11) | the tree | suite |
| QC-35 | no outbound connection | `pytest tests/` · layer 3 | the tree | suite |
| QC-36 | typed text shown as text | `pytest tests/e2e/` · layer 5 | the change | suite |
| QC-37 | saved data read as data | `pytest tests/` · layers 2 and 6 | the tree | suite |
| QC-38 | rules before state changes | `pytest tests/` · layer 3 (AC-12) | the tree | suite |
| QC-39 | test dependencies pinned, both sets, and each image's base tag | `pytest tests/` · layer 6 | the tree | suite |
| QC-39 | each lock file in step with its manifest | `uv lock --check` (the root); `uv lock --check --project .behave` (the scenario folder, where present) | the tree | suite, for the root; `development-design`, for a change to `.behave/pyproject.toml` or `.behave/uv.lock` |
| QC-40 | advisories against both lock files | `uv audit --locked` (the root); `uv audit --locked --project .behave` (the scenario folder, where present) | the tree | `development-security`, on every change |
| QC-42 | file writes | `pytest tests/` · layers 2 and 6 | the tree | suite |
| QC-43 | sockets | `pytest tests/` · layer 6 | the tree | suite |
| QC-44 | clock reads | `pytest tests/` · layer 6 | the tree | suite |
| QC-45 | console writes | `pytest tests/` · layer 6 | the tree | suite |
| QC-46 | stored fields, the display choices included | `pytest tests/` · layer 2 | the tree | suite |
| QC-47 | `data/` ignored | `git check-ignore -q data/probe`; `pytest tests/` · its test — both in a Git repository only | the tree | suite |
| QC-48 | response time | `python3 tests/timed_run.py` | the tree | `development-implementation`, on the owner's machine |
| QC-48 | no test in the suite times the tracker with the machine's clock | `pytest tests/` · layer 6 | the tree | suite |
| QC-49 | save before current | `pytest tests/` · layer 3 (AC-18) | the tree | suite |
| QC-50 | atomic replace | `pytest tests/` · layer 2 (AC-9) | the tree | suite |
| QC-51 | unreadable data untouched | `pytest tests/` · layer 2 (AC-7) | the tree | suite |
| QC-52 | one tracker per location | `pytest tests/` · layer 2 (AC-16) | the tree | suite |
| QC-53 | one action at a time | `pytest tests/` · layer 3 | the tree | suite |
| QC-54 | read once at start | `pytest tests/` · layer 3 | the tree | suite |
| QC-55 | start message first | `pytest tests/e2e/` · layer 5 | the tree | suite |
| QC-56 | failure path | `pytest tests/` · layer 3 (AC-18) | the tree | suite |
| QC-57 | no Python error text on a page | `pytest tests/` · layer 3 (AC-18) | the tree | suite |
| QC-58 | refused start | `pytest tests/` · layer 2 | the tree | suite |
| QC-59 | Python floor declared | `pytest tests/` · layer 6 | the tree | suite |
| QC-61 | no OS check | `pytest tests/` · layer 6 | the tree | suite |
| QC-62 | formatting | `ruff format --check .` | the tree | `Test command:`, ahead of the suite |
| QC-62 | lint | `ruff check .` | the tree | `Test command:`, ahead of the suite |
| QC-62 | types | `mypy main.py errors.py domain application persistence web` | the tree | `Test command:`, ahead of the suite |
| QC-63 | confirmed actions' pages: 202 for a pending confirmation, `no-store`; the bare 404 | `pytest tests/` · layer 3; `pytest tests/e2e/` · layer 5 | the tree | suite |
| QC-64 | one verified fake per contract | `pytest tests/` · layers 2 and 6 | the tree | suite |
| QC-65 | the surface's files | `pytest tests/` · layer 6 | the tree | suite |
| QC-66 | `tokens.css` is the design system's | `pytest tests/` · layer 1 | the tree | suite |
| QC-67 | values from tokens; no inline style | `pytest tests/` · layers 4 and 6 | the tree | suite |
| QC-68 | both themes complete; failing pairs unused | `pytest tests/` · layers 1 and 3 | the tree | suite |
| QC-69 | the page whole without its script | `pytest tests/` · layer 4 | the tree | suite |
| QC-70 | fonts declared from the copy, one family per stack | `pytest tests/` · layer 6; `pytest tests/e2e/` · layer 5 | the tree | suite |
| QC-71 | the surface imports nothing | `pytest tests/` · layer 6 | the tree | suite |
| QC-72 | nothing imported from tracker17's copy | `pytest tests/` · layer 6 | the tree | suite |
| QC-73 | the surface writes no word and moves no focus | `pytest tests/` · layer 6 | the tree | suite |
| QC-75 | `/surface/` confinement | `pytest tests/` · layer 3 | the tree | suite |
| QC-76 | no test fetches, builds or pulls | `pytest tests/` · layer 6; the network-off run of AC-2 | the tree | suite |
| QC-77 | the script's reach | `pytest tests/` · layer 6 | the tree | suite |
| QC-78 | font licences in the copy | `pytest tests/` · layer 6 | the tree | suite |
| QC-79 | every screen, both themes, both motion settings | `pytest tests/e2e/` · layer 5 | the tree | suite |
| QC-80 | 1,000-slab board within 1 second | `pytest tests/e2e/` · layer 5, its timing test alone | the tree | `development-implementation`, on the owner's machine |
| QC-81 | the unreadable-data page | `pytest tests/` · layers 3 and 4; `pytest tests/e2e/` · layer 5 | the tree | suite |
| QC-82 | a leg that cannot start fails, a missed start press among them; no test run again; what each leg drove named, with its number of launches on a started leg's release line or a missed press's failure line, and none where no launch was made | `pytest tests/` · layer 6 and the harness test | the tree | suite |
| QC-83 | long motion stilled; moves end in five seconds | `pytest tests/e2e/` · layer 5 | the tree | suite |
| QC-84 | view transitions; input reaches the live page | `pytest tests/` · layer 6; `pytest tests/e2e/` · layer 5 | the tree | suite |
| QC-85 | display choices on the root | `pytest tests/` · layer 4; `pytest tests/e2e/` · layer 5 | the tree | suite |
| QC-86 | the tracker reached at its own address | `pytest tests/` · layer 6; `pytest tests/e2e/` · layer 5 | the tree | suite |
| QC-87 | the image build keeps every signature check | `pytest tests/` · layer 6 | the tree | suite |
| QC-88 | the runtime reached through one socket, never the home | `pytest tests/` · layer 6 and the harness test | the tree | suite |
| QC-89 | every leg clicks with its library's pointer press | `pytest tests/` · layer 6 | the tree | suite |
| QC-90 | the browser libraries' stand-ins are checked mocks; only each adapter's unit tests import its library | `pytest tests/` · layer 6 | the tree | suite |

QC-12, QC-25, QC-26, QC-27, QC-41, QC-60 and QC-74 are review gates and have no row. QC-40's row
is its audit only: its window, its version choice, its browsers and its base images stay a review at
`development-design`. QC-87's row is its walk of the build definitions only: that a mismatched
driver or a failed signature fails the build and keeps the previous image stays a review at
`development-design`. QC-48's and QC-80's measurements are gated once, at implementation, and never
in the suite; that no other test fails on a duration stays a review at `development-design`.

---

## NFDR Review Notes

- **RN-1:** This document carries tracker17's NFDR at version 33 by reference, and its header states
  the carry rule — *because* ADR-0001 records the carry, which follows the SRS's, the SDD's and the
  FDR's own (SRS RN-1; SDD RN-1; FDR RN-1). The rule differs from the FDR's in one place: inside a
  carried entry, an `ADR-n` names tracker17's record, because tracker18's log is numbered from
  ADR-0001 by its own skill and the two logs' numbers mean different decisions. The owner's seat
  confirmed the carry, and at version 2 its two additions are folded in: tracker17's log is pinned
  to commit `da7d9b4` as well as its date, and the carry rule's last bullet reads a carried check's
  browser or library as tracker17's, which tracker17's QC-63 needed and restating QC-63 alone would
  not cover for a later case (`products/tracker18/docs/trail/architecture/cycle-1.md` § 2.1). *(re:
  the header; every carried entry)*
- **RN-2:** This run read inputs beyond the three the skill names first, and says which so the next
  run can reproduce it: tracker17's NFDR and decision log, because the SDD carries the design they
  record (SDD RN-2 read them too); `<CORE>/doctrine/engineering/quality_defaults.md`'s headings and
  its § The boundary set, `arch_defaults.md`'s headings, `testing_doctrine.md` § *A test reads
  nothing of the machine it runs on*, the JavaScript packet's router, `quality_gates.md`, `testing.md`
  and the runtime section of `toolchain.md`, `<CORE>/templates/behave-starter/README.md`,
  `<CORE>/prompts/gate_suite.md`'s § Step 3, § The check and § The environment entry, and
  `<CORE>/tools/empty_home.py`'s opening and `toolchain_dirs`. It read the PRD, UXD, DESIGN and
  CONTENT only as `Inputs read:` says: no entry here derives from their bodies beyond what the SDD
  and the SRS cite. *(re: the header)*
- **RN-3:** Nine carried entries are restated, each because a tracker18 upstream fact moved its
  text. QC-1: a sixth part (ADR-0002). QC-7: tracker17's clause for `GET /style.css` is
  `GET /surface/<path>` here, answered 200 in both states, because the unreadable-data page is drawn
  in the same stylesheet and fonts (SDD § 4 SF-2, DC-4); the rest of QC-7 carries, with its tests.
  QC-11: SDD § 4 TS-3 and TS-4 add four surface rows whose entry points are a stylesheet's opening
  comment and a fonts README. QC-23: `web` serves the surface and writes no style. QC-27: the browser
  interface now holds the surface. QC-34: SEC-3's policy allows one script. QC-39 and QC-40: the
  browser-driving library and who chooses the browser moved (ADR-0005). QC-46: DR-7's two fields.
  *(re: QC-1, QC-7, QC-11, QC-23, QC-27, QC-34, QC-39, QC-40, QC-46)*
- **RN-4:** Seven entries strengthen the SDD's text beyond a direct reading, each logged here.
  **QC-67**'s walk names the literal forms it fails on, because SF-1 says every value comes from
  `tokens.css` and names no check; it leaves lengths and angles to review, because the tower classes
  are percentages SF-1 allows. **QC-69** turns EX-2's "every interaction is a link or a form
  submission" into a check that no button sits outside a form and no element carries an inline
  handler, which SEC-3's policy would refuse at run time but no test would name. **QC-71** and
  **QC-73** give the surface's *Must not own* column (SDD § 3) checkable forms. **QC-75** is a
  path-confinement obligation the SDD does not state: serving files by the request's path opens the
  saved data and the code to a `..` request, and `quality_defaults.md` § Input at the boundary is the
  floor it applies. Two architects reading SF-2 would derive the same rule, so it is derived, not
  routed. **QC-77** names the reach MO-3's "makes no request, stores nothing" forbids. **QC-82**'s
  harness test is how TS-1's release line becomes something a check can fail on. *(re: QC-67,
  QC-69, QC-71, QC-73, QC-75, QC-77, QC-82)*
- **RN-5:** § 8 records no environment entry — *because* the repository that holds tracker18 tracks
  no CI configuration: its `.github/` holds three issue templates and no workflow, as
  `git ls-files` read on 2026-11-17, and by `<CORE>/doctrine/engineering/languages/README.md`
  § Gate environment defaults a product with no CI runs its gates on the owner's Mac. tracker17, in
  the same repository, records the same reading (its NFDR RN-54). The gate tool's check,
  `<CORE>/prompts/gate_suite.md` § The check, takes a change key and a change worktree, and this run
  is not in a change, so the check was not run; the reading is the defaults' own text. *(re: § 8)*
- **RN-6:** The Behave call is `behave`, and the way in is `browser` — *because* tracker18 is a
  product this repository owns, with code, that a person uses (the owner's first criterion of
  2026-11-10), and its card's `Test command:` reads `pytest tests/`, not `none`. The way in is
  `browser` for the reason tracker17's is, and more strongly: what tracker18 adds shows only in a
  browser. The starter's browser way in drives Playwright's headless Chromium, which is the kind of
  engine build SRS NFR-11 and ADR-0005 turned down for the end-to-end layer. Layer 7 is not layer 5,
  so the pick breaks no requirement, but a reader could take a Behave pass for a browser pass. The
  owner's seat confirmed the call and the pick, with one correction folded in at version 2: § 9 had
  said layer 7 fails no gate, which is false once the card reads `behave`, because the chain's QA
  step and its close then run scenarios before every seal. § 9 now says so, and names the Chromium
  install the starter needs (`products/tracker18/docs/trail/architecture/cycle-1.md` § 2.3). *(re:
  § 9, the two Behave lines and the layers 6 and 7 bullet)*
- **RN-7:** Three upstream decisions earn no record and no entry of their own. SDD § 9 TO-6, a tower's
  height as a class per percent, and TO-7, the fonts unconverted, each fail the reversal gate: TO-6
  undoes with one allowance in the page policy and TO-7 with a conversion step. Their obligations
  are QC-67's and QC-70's, tracing to the SDD. SDD § 4 RT-5's address is a value one constant holds,
  cheap to change, and FDR R-132 states the behaviour. *(re: QC-67, QC-70; the log)*
- **RN-8:** § 9 and ADR-0005 record that the end-to-end layer reads the machine's installed browsers
  and a driver cache under the home folder, and that the gate tool's empty home carries no Selenium
  cache — *because* `testing_doctrine.md` § *A test reads nothing of the machine it runs on* forbids
  both a home-folder cache and a dependence on the system's own tools, while SRS NFR-11 requires the
  released browsers, which are the system's own tools by that section's words. This run records what
  the SDD decided and resolved nothing. The question was the owner's, and at version 3 their answer
  is folded in (RN-12). The tool's side is the finding
  `docs/findings/2026-11-17_the-empty-home-carries-no-selenium-driver-cache.md`. *(re: § 9; ADR-0005;
  QC-76, QC-79, QC-80, QC-82 to QC-85)*
- **RN-9:** At version 2, the project card still read `Languages: <blank>`, its `Behave:` line still
  carried both forms, and its `Test command:` named `pytest tests/` from the change worktree's root,
  where an internal product prefixes its product path. At version 3 the card reads
  `Languages: Python, JavaScript` and `Behave: behave`, and its `Test command:` prefixes
  `products/tracker18`, so what this note owed is written and the start check no longer stops a
  launch on it. The rest of this note stands as version 2 wrote it. Each is the `product-card` step's to write after this
  run, as SDD § 3 and RN-6 already say of the languages; this document edits no card. With the Behave call
  confirmed (`products/tracker18/docs/trail/architecture/cycle-1.md` § 2.3), the `Behave:` line is
  owed `behave`. Until it reads that, a launch that names tracker18
  and is not a definition run stops at its start check. *(re: § 9, § 10)*
- **RN-10:** § 9 records that `motion.js` has no Node gate — *because* ADR-0003 reads the SDD's test
  layers and pins as leaving Node out, and the JavaScript packet's runtime cannot reach a browser
  script's behaviour. The SDD never states it, so it is reconstructed. The CTO's lane was answered in the
  owner's seat: confirmed, with one addition folded in at version 2. The parse catch is named: QC-84's
  departing-mark test, the one test that relies on the script in every browser, and QC-84's tail and
  § 9 say a change that drops or narrows it removes the catch
  (`products/tracker18/docs/trail/architecture/cycle-1.md` § 2.2). The SDD does not change. *(re:
  § 9; QC-84; ADR-0003)*
- **RN-11:** Version 2 folds three answers and leaves one item open — *because* the owner's seat
  answered §§ 2.1 to 2.3 of the first companion and left § 1.1, the gate tool's missing Selenium
  driver cache, for the owner: every way out of it lands in shared core, the SDD or the SRS, not here
  (`products/tracker18/docs/trail/architecture/self_answer-1.md` § 1.1). Every fold traces to that
  round's trail, `products/tracker18/docs/trail/architecture/cycle-1.md`. ADR-0001 and ADR-0003 move
  to Accepted, because nothing about them is still open. ADR-0005 stays Proposed, because § 1.1 lands
  in it. RN-8 and § 9's bullet on what layer 5 reads of the machine stand as written. Nothing
  untouched by an answer was re-derived. This document stays Draft while the companion is on disk.
  *(re: the header; ADR-0001, ADR-0003, ADR-0005)*
- **RN-12:** Version 3 folds the owner's answer to the second companion's one item and removes the
  companion — *because* the owner picked option (a) (`products/tracker18/docs/trail/architecture/cycle-2.md`
  § 1.1). The end-to-end layer's two reads of the machine, its installed browsers and the driver
  cache under the home folder, are the owner's accepted exception to `testing_doctrine.md`
  § *A test reads nothing of the machine it runs on*, and the gate tool's empty home is to carry
  Selenium's cache across. The fold reads option (a) in the corrected form of
  `products/tracker18/docs/trail/architecture/self_answer-3.md` § 1.1, as `self_answer-4.md` directs:
  the setting is `SE_CACHE_PATH` at the home folder's `.cache/selenium`, because Selenium Manager
  reads no `XDG_CACHE_HOME`. Both halves land in shared core, which these records do not edit, and
  neither is in the pinned core as read on 2026-11-17, so ADR-0005's Consequences and Dependence and
  § 9's layer 5 bullets now name that dependence and what fails until it lands, where they named an
  open question. ADR-0005 adds the declined option (b) to its alternatives and names the cache's
  `se-config.toml` outranking `SE_OFFLINE`, as that round asked. It moves to Accepted, because
  nothing about it is still open. Where the core change is made, in this instance's copy or in the
  public KensaiApp it is cloned from, is not these records' to say. Nothing an answer did not touch
  was re-derived. *(re: the header; § 9; ADR-0005; RN-8, RN-9)*
- **RN-13:** Version 4 restates QC-40's verification with an audit command and adds its § 10 row
  — *because* the owner's seat answered the PM's item that QC-40 named none
  (`products/tracker18/docs/trail/architecture/cycle-3.md` § 3.1;
  `products/tracker18/docs/trail/architecture/self_answer-5.md` § 3.1). The obligation is not new:
  it is `quality_defaults.md` § Dependencies, which tracker17's QC-40 realized and this document
  already restated, and whose machine check is "the language packet's audit command, run as a
  gate". The Python packet names none, so the product names `uv audit`, which needs no install
  beyond B-4's uv and reads exactly the sets `uv sync --locked` installs. It is gated at
  `development-security`, which runs the NFDR's audit on every change, and kept out of the suite for
  the network and the moving database. QC-40's text replaces tracker17's "no audit command exists
  for this product", and QC-40 leaves § 10's closing list of review gates. Three things the answer
  names stay as they are, and a reader should not take the audit for them: `uv audit` reports itself
  experimental, so a changed output that the security step cannot read is reported as an audit that
  did not run; it does not reach the browser build `.behave/` installs or the four browsers, which
  stay with the vendor-release comparison at review; and an advisory published between changes is
  read at the next change, not before. This document names no *Advisory exception record*, so
  `development-security`'s default record applies, and `uv audit` reads no record (it takes an
  exception as `--ignore <ID>`): the first exception will be reported as one the audit does not
  read. No advisory is open today, so the answer leaves that wiring to the first exception, and
  this run leaves it there. No record moves: ADR-0005's dependence on uv is not widened, because uv
  is already B-4's prerequisite. Nothing an answer did not touch was re-derived. *(re: the header;
  QC-40; § 10)*
- **RN-14:** Version 5 adds § 9's bullet on the fresh-clone test — *because* the PM raised that § 9
  named layer 5 as the only test that reads the machine, and the owner's seat answered it with three
  corrections to the line the PM drafted (`products/tracker18/docs/trail/architecture/cycle-4.md`
  § 3.1; `products/tracker18/docs/trail/architecture/self_answer-6.md` § 3.1). The bullet states the
  commands' environment as the test builds it, says the test clones the commit and not the working
  tree, and keeps the two fail-not-skip clauses. It names the test's two forbidden reads and does not
  put them under layer 5's acceptance, which was asked and given for the end-to-end layer only
  (`products/tracker18/docs/trail/architecture/cycle-2.md` § 1.1). Whether they are accepted is the
  owner's, because doctrine is the owner's (`<CORE>/roles/CROSS_ROLE.md` § 3). That is the
  companion's item 2.1, so this document is Draft while it waits. If the owner overrides it and the
  test leaves `pytest tests/`, the bullet narrows to what stays in the suite. § 10 gains no row: the
  test checks SRS FR-4 and C-7, which are behaviour, and verifies no QC. No record moves: no record
  decided the test, and SDD § 6 `first-board` verifies the setup instructions by its *Artifact* line
  and the owner's run-through. Nothing an answer did not touch was re-derived. *(re: the header;
  § 9)*
- **RN-15:** Version 6 corrects § 9's bullet on the fresh-clone test, with no answer folded —
  *because* the owner's-seat round that left item 2.1 for the owner found the bullet named two of the
  test's forbidden reads and the test makes three
  (`products/tracker18/docs/trail/architecture/self_answer-7.md` § 2.1). This run checked it against
  `tests/integration/test_fresh_clone.py`: the main test reads every file under `data/` before and
  after its run (`_data_state`), and `.gitignore` ignores `data/`. The rule's list does not name that
  read; it falls under the rule's opening sentence, which allows only what is committed beside a test
  or made by it. The bullet now names it, and still says none of the three is decided. The
  companion's item 2.1 is rewritten to match. Its draft now keeps the tools read and removes the
  other two, because the version 5 draft's reason for keeping the history read was wrong: the test
  clones the local repository, not what a stranger clones, so a copy it builds from the files beside
  it checks the same thing and holds the edit in hand. The item was unanswered, so no owner's words
  changed. No obligation moved: the bullet describes a test that verifies no QC, so § 10 gains no
  row, and no record moves. Nothing else was re-derived. *(re: the header; § 9)*
- **RN-16:** Version 7 splits the question on the fresh-clone test in two, with no answer folded —
  *because* the owner's-seat round that read item 2.1 found it asked two questions with different
  owners, and moved one out as item 2.2 (`products/tracker18/docs/trail/architecture/self_answer-8.md`
  § 2.1, § 2.2). Removing a read that `testing_doctrine.md` § *A test reads nothing of the machine it
  runs on* forbids applies the rule and asks no one for anything. Keeping one is an exception to core
  doctrine, which only the owner grants (`<CORE>/roles/CROSS_ROLE.md` § 3). That round left 2.2's slot
  empty, as a run that raises an item does, so § 9 carries 2.2 as a draft, not a decision. This run
  checked the round's four additions against the files. `_clone` reads `rev-parse HEAD`, and
  `_stand_in_source` already builds a repository in a folder the test makes. `first_line_findings` and
  `page_findings` are in the test, and `tests/unit/test_address.py` and
  `tests/integration/test_saved_data.py` hold `main` to `DEFAULT_LOCATION`, the product's own `data/`.
  `check_test_isolation.py`'s `commit` kind matches a hex token that names a real commit, so it does
  not see a read of `HEAD` made at run time, and § 9's bullet says so, so that no reader takes the
  hook for a guard. Item 2.1 is rewritten to ask only about the tools; its overrides that kept the
  history read, or all three reads, are 2.2's now. Neither item was answered, so no owner's words
  changed and no trail cycle is written. The test is the delivery tier's to change, and § 9's
  description changes with it. § 10 gains no row, because the test verifies no QC (RN-14), and no
  record moves. Nothing else was re-derived. *(re: the header; § 9)*
- **RN-17:** Version 8 folds the owner's-seat answer to the fifth companion's item 2.2 and leaves item
  2.1 open — *because* that round confirmed taking the fresh-clone test's history read and saved-tasks
  read out, with one addition (`products/tracker18/docs/trail/architecture/cycle-5.md` § 2.2;
  `products/tracker18/docs/trail/architecture/self_answer-9.md` § 2.2). Removing a read that
  `testing_doctrine.md` § *A test reads nothing of the machine it runs on* forbids applies the rule, so
  the owner's seat could answer it (RN-16). § 9's bullet now says both reads are turned down, and
  carries the addition: the copy takes only files on disk when the test runs, because a listing from
  `git ls-files --cached` still names a file deleted and not yet staged, and it keeps the product at
  `products/tracker18/`, which the README's second command and the first-line check read. The test
  has not changed (no commit to it since version 7 read it), so the bullet still describes both reads
  as in it, and says what it will say once they are out. The change is the delivery tier's. Item 2.1
  stays the owner's: the round after left it for them, the fourth to do so
  (`products/tracker18/docs/trail/architecture/self_answer-10.md` § 2.1). That round found the draft
  silent on the test's stand-in cases, which also start `git` and `/bin/sh`
  (`_stand_in_source`, and `_stand_in_run` through `run_fresh_clone`), as this run checked in the test
  file. The item's draft and § 9's bullet now say the exception would cover the whole file. That is a
  correction to an unanswered draft, so no owner's words changed. § 10 gains no row, because the test
  verifies no QC (RN-14), and no record moves. Nothing else was re-derived. *(re: the header; § 9)*
- **RN-18:** Version 9 folds the owner's answer to the sixth companion's one item and removes the
  companion — *because* the owner confirmed that the fresh-clone test keeps the real `git`, `/bin/sh`
  and command folders, and changed the reason (`products/tracker18/docs/trail/architecture/cycle-6.md`
  § 2.1). The draft had called keeping them an exception to `testing_doctrine.md` § *A test reads
  nothing of the machine it runs on*. The owner's words: "this is not a unit test. a test that needs an
  external resource cannot be a unit test. it can be *integration* or higher level in the pyramid, but
  a test that must use an external resource is not a unit test. mocking git isn't the solution." § 9's
  bullet now records the test as layer 2, which § *A unit test hands its unit fakes and touches nothing
  real* says is where real processes belong, and says it fails, never skips, where `git` or `/bin/sh`
  is missing; this run found no skip in the test file. One disagreement is left, and it is not these
  records' to settle: the pinned core's § *A test reads nothing of the machine it runs on* says it
  holds on every layer and that a test fakes the system's own tools, and § *A fake is verified against
  its port's contract* lets a layer-2 run start only a program the test wrote or the suite's own
  interpreter. Read as written, both forbid what the owner allowed. The rule is shared core's, so this
  run changes no core text and files the gap as a finding
  (`docs/findings/2026-11-18_the-machine-rule-binds-every-layer-where-the-owner-reads-real-resources-above-layer-1.md`).
  The owner's reading bears on layer 5's two machine reads too, which § 9 still calls an exception
  (RN-12). That bullet is left as the owner accepted it, because this answer did not touch it. The
  history read and the saved-tasks read stay turned down (RN-17), and the test change they need is
  still the delivery tier's. § 10 gains no row, because the test verifies no QC (RN-14), and no
  record moves: no record decided the test. Nothing else was re-derived. *(re: the header; § 9)*
- **RN-19:** Version 10 returns this document to Draft, with no answer folded — *because* a companion
  is open again, and this document is Settled only when none is. The PM raised the companion's item
  3.1 against QC-40 from downstream. The browser build that `.behave/`'s browser-driving library
  installs is one QC-40 covers. `.behave/pyproject.toml` pins `playwright==1.65.1`, as this run
  checked, and that release installs Chromium 158.0.8127.18. The item reads Chrome's Stable posts of
  2026-11-11 and 2026-11-17 as each carrying a Critical set that build lacks, and finds no Playwright
  release that carries both. The 30-day windows close on 2026-12-11 and 2026-12-17. QC-40 allows three
  answers: a dated exception recorded here, replacing or removing the library, or moving the pin
  within the window. An exception to a Critical advisory is the owner's alone (tracker17's QC-40), so
  this run drafts no choice. The owner's-seat round re-read the sources on 2026-11-19 and left the item
  for the owner with a worked answer (`products/tracker18/docs/trail/architecture/self_answer-13.md`
  § 3.1). That round also found that moving the pin, as the item frames it, can never be met. Chrome's
  posts name only the fixes new in each release, so no later post will ever say a build carries an
  earlier set. Whatever the owner picks, the fold needs a test for when a build carries a set, so that
  an exception has a condition that ends it. QC-40's text is unchanged: it states the rule, and the
  item asks how this product meets it. The fold writes the owner's answer as the Review Note QC-40
  names. § 10 gains no row and no record moves. Nothing else was re-derived. *(re: the header; § 2
  QC-40)*
- **RN-20:** Version 11 records the owner's dated exception under QC-40 and removes the companion —
  *because* the owner answered the seventh companion's one item, raised by the PM, with "record a
  dated exception" (`products/tracker18/docs/trail/architecture/cycle-7.md` § 3.1). The terms are the
  ones tracker17's companion item 2.1 drafts for the same build, which the owner confirmed in the same
  answer. This note is the exception, the Review Note tracker17's QC-40 names as the only way to be
  past the window without being late:
  - **What it covers.** Chromium 158.0.8127.18, the build `playwright==1.65.1` installs in `.behave/`
    (`.behave/pyproject.toml` line 8), against the Critical sets in Chrome's Stable posts of 2026-11-11
    (branch 157) and 2026-11-17 (158.0.8127.36). Nothing else. A later Critical set against the same
    build gets its own 30 days from its post, and its own call to the owner if it runs past them.
  - **Why.** No Playwright release lets the pin move: the newest, 1.65.2, installs Chromium
    159.0.8154.6, which carries neither set by the test below
    (`system/projects/tracker18/docs/2026-11-19_behave-browser-build.md`, read 2026-11-19). The
    browser drives only tracker18's own local pages in tests, headless, on the owner's machine, and is
    given no hostile web content. QC-34's page policy keeps every resource those pages fetch at the
    tracker's own address.
  - **How long it holds.** Until the pin moves to a build that carries both sets, and no later than
    2027-01-15. On that date, with the pin not moved, the exception ends and is not extended; QC-40's
    review at `development-design` then finds the build late, and the next move is the owner's again.
  - **When a build carries a set.** A build carries a Critical set when its version is at or above a
    Chrome Stable build that Chrome published on or after that set's post, on the same branch or a
    later one. **This is inferred from how Chrome ships, not stated by Chrome:** a Chrome post lists
    only the fixes new in its release, so no later post will ever name a build as carrying an earlier
    set. The basis is Chrome's own Stable channel, which on 2026-11-17 moved users from 157.0.8103.78 to
    158.0.8127.36 (`products/tracker18/docs/trail/architecture/self_answer-13.md` § 3.1). By the test,
    158.0.8127.36 carries both sets on branch 158. Playwright's Chromium line has already moved to
    branch 159, so in the owner's words, today a Playwright release qualifies when its Chromium is
    159.0.8154.13 or higher, the first branch-159 Stable build (Chrome's Early Stable post of
    2026-11-18).
  - **How it is watched.** QC-40 already watches the browser: at each `development-design` review the
    installed build is compared with the vendor's security releases (tracker17's QC-40). That
    comparison reads a build against the test above, and the exception ends on the day the pin moves
    to a build that passes it.
  The exception is a Review Note and not an entry in `development-security`'s default advisory record,
  because neither audit command QC-40 names reaches the browser build (RN-13): no advisory ID is ignored
  by any audit. QC-40's rule is unchanged; only its trace gains a pointer here. § 10 gains no row,
  because QC-40's browser half is a review gate, and no record moves: no record decided the `.behave/`
  pin, and ADR-0005's four-browser layer is untouched. Nothing is left for the owner, so the companion
  is removed and this document is Settled. Nothing else was re-derived. *(re: the header; § 2 QC-40)*
- **RN-21:** Version 12 folds the owner's answers to the eighth companion's two items and removes the
  companion — *because* the owner answered both, each raised by the PM against § 9
  (`products/tracker18/docs/trail/architecture/cycle-8.md` §§ 3.1 and 3.2; the reasoning is
  `products/tracker18/docs/trail/architecture/self_answer-17.md`). This run checked each claim the
  answers rest on against the files.
  - **3.1, confirmed with addition.** The fresh-clone test changed on `main`: `_clone`
    (`tests/integration/test_fresh_clone.py` lines 185–211) lists the product's files with
    `git ls-files`, copies those on disk to `products/tracker18/` of a folder of the run's own, makes
    it a repository and clones it, and the file holds no `rev-parse` and no `HEAD` read. § 9's
    bullet said it cloned the checkout's commit, read three things of the machine and read `HEAD`;
    all three were false, and the bullet now says what the test does. The owner's four additions are
    in it: (a) the listing is the index's, so a file new on disk and never staged is not copied, and
    "the edit in hand" holds for tracked files that were edited or deleted; (b) the choice version 8
    left to the delivery tier is settled, the listing less the listed files missing on disk, and "is
    to build" became "builds"; (c) the three fail-not-skip clauses stand, because `_clone` runs
    `git ls-files` with `check=True`; (d) the `data/` read stays turned down
    (`products/tracker18/docs/trail/architecture/cycle-5.md` § 2.2; RN-17) and stays in the test,
    `_data_state` at lines 459, 523 and 536, until the delivery tier takes it out. "No commit-time
    check catches it" now speaks of that read alone, with the reason restated: the HEAD clause was
    the old reason and is gone, and `check_test_isolation.py`'s four kinds of hit (the home folder,
    a home lookup, a project's private path, a real commit) do not include a read of the product's
    own `data/`.
  - **3.2, answered.** The Behave README scenarios' copy is held to the same rule. § 9 had turned the
    history read down for `tests/integration/test_fresh_clone.py` only, and said nothing of
    `.behave/features/readme_copy.py`, whose `clone_repository` reads `git rev-parse HEAD` and checks
    that commit out. `testing_doctrine.md` § *A test reads nothing of the machine it runs on* holds
    on every layer and names a commit of the repository's history among the forbidden reads, and its
    one exception does not reach layer 7, so the narrower reading was a gap in this record, not a
    distinction it drew. A new § 9 bullet states the rule for that copy and how it differs from the
    pytest copy: it holds every file of the repository that holds the tracker, each at its own path,
    because `.behave/features/the_readme_runs_tracker17_beside_tracker18.feature` starts tracker17
    from the top of the copy. It says the scenario still clones the commit until `readme_copy.py`
    changes, which is the delivery tier's, with layer 7 QA's. It says no commit-time check catches
    the read, because `readme_copy.py` matches none of `check_test_isolation.py`'s test-file
    patterns, as this run checked against the pattern.
  § 10 gains no row: the fresh-clone test verifies no QC (RN-14), and no entry is verified by the
  Behave scenarios. No record moves: no record decided either copy, and ADR-0005's four-browser layer
  is untouched. Nothing is left for the owner, so the companion is removed and this document is
  Settled. Nothing else was re-derived. *(re: the header; § 9)*
- **RN-22:** Version 13 folds the owner's answer to the ninth companion's one item and removes the
  companion — *because* the PM raised that § 9 still said the fresh-clone test reads the saved tasks
  under `data/`, and the owner's seat confirmed it with three additions
  (`products/tracker18/docs/trail/architecture/cycle-9.md` § 3.1; the reasoning is
  `products/tracker18/docs/trail/architecture/self_answer-18.md` § 3.1). This run checked the claims
  against the files: in `tests/integration/test_fresh_clone.py`, `_data_state`, `PRODUCT_ROOT /
  "data"` and a saved-task read are all absent, and the four tests the bullet now names exist in the
  three files it names. § 9's bullet says the test reads one thing of the machine, the system's own
  tools. The before-and-after `data/` sentence goes with its "Git ignores that folder (QC-47)"
  clause, as do the "two questions, not one" sentence, the "saved-tasks read is still in it"
  sentence with its instruction, and the "No commit-time check catches the `data/` read" sentence,
  which had no read left to speak of. QC-47 is unchanged. The owner's three additions are in it: (a)
  the opening says, in one sentence, that both reads version 8 turned down are out, and the bullet
  cites the change by what it did; (b) the four tests that fail when a run would write into the
  operator's saved tasks are named, by name and not by line number, as the reason the comparison
  could go; (c) RN-15 to RN-18 and RN-21, which record the read, stay as they are, as history. § 10
  gains no row: the fresh-clone test verifies no QC (RN-14). No record moves: no record decided the
  read. Nothing is left for the owner, so the companion is removed and this document is Settled.
  Nothing else was re-derived. *(re: the header; § 9)*
- **RN-23:** Version 14 folds the owner's answers to the tenth companion's two items and removes the
  companion — *because* the PM raised both and both are answered
  (`products/tracker18/docs/trail/architecture/cycle-10.md` §§ 3.1 and 3.2; the reasoning for 3.2 is
  `products/tracker18/docs/trail/architecture/self_answer-19.md`). This run checked the claims
  against the files.
  - **3.1, the gate picked.** The owner chose that § 10's three QC-62 rows name a gate that runs
    their commands, that the suite gain no test for them, and that this record pick the gate. It is
    the project card's `Test command:`, with the three commands typed in the product root ahead of
    pytest. That command is the one gate that runs by itself on every change: the gate tool runs it
    at `development-implementation`, at `development-code-integrity` and before the seal, and a
    non-zero exit fails each. No pipeline step runs a § 10 row because the row names it.
    `development-security` runs QC-40's audit because its own steps look for an audit, and a
    `development-plan` task gate holds what that plan chooses to write, which makes it a review, not a
    gate that runs. `product-card` writes the card's `Test command:` from this document's gates (its
    prompt's § *`Test command:`*), so the three reach the card when it next runs. Until then nothing
    runs them, and § 10's preamble says so. They run in the product root, not at the repository's
    top, because mypy reads `[tool.mypy]`, with its `python_version = "3.11"`, from the
    `pyproject.toml` in the folder it starts in. In a disposable clone at the commit this run read,
    typed in the product root, `ruff format --check .` reported 200 files already formatted, `ruff
    check .` passed all checks, and the mypy line found no issues in 28 source files, each exiting 0,
    so the gate does not start red. The carried QC-62 is not restated: its text names the commands,
    and the gate is § 10's. No record: moving a row's gate is a one-line change and fails the
    hard-to-reverse gate.
  - **3.2, confirmed with addition.** `.behave/features/readme_copy.py` holds no `rev-parse` and no
    `HEAD` read, and its docstring says the copy is built from the files on disk. § 9's Behave README
    bullet drops the four sentences from "The scenario still clones the commit." to "When that change
    lands, this bullet drops this sentence.", including the one naming who changes `readme_copy.py`,
    and "is to be built" becomes "is built". One more phrase moves, because the dropped sentences held
    its subject: "No commit-time check catches the read" had no read left to point at, so it now says
    that no commit-time check would catch a read of the machine here, with its reason unchanged. The
    rest of the bullet stands. The header lines and RN-21 that record the old read stay, as history.
  - **Found while walking, fixed in place.** § 10's preamble said the card's `Test command:` runs
    `pytest tests/` and `pytest tests/e2e/`. The card runs `pytest products/tracker18/tests/` alone, by
    the owner's call, and `tests/conftest.py` keeps `pytest tests/` from collecting `tests/e2e/`. So
    the preamble now says the second run joins once that folder holds a test, and that until then no
    gate runs a row whose command is `pytest tests/e2e/`. No row changes for it.
  § 10 gains no row and loses none. No record moves. Nothing is left for the owner, so the companion
  is removed and this document is Settled. Nothing else was re-derived. *(re: the header; § 9; § 10)*
- **RN-24:** Version 15 folds the owner's-seat answer to the eleventh companion's one item and removes
  the companion — *because* the PM raised it and it is answered
  (`products/tracker18/docs/trail/architecture/cycle-11.md` § 3.1; the reasoning is
  `products/tracker18/docs/trail/architecture/self_answer-20.md` § 3.1). This run checked the claims
  against the files: the pinned `<CORE>/tools/empty_home.py` is version 1.2.0 and its `toolchain_dirs`
  sets `SE_CACHE_PATH` to the home folder's `.cache/selenium`, `changes` puts that into the home it
  builds, `gate_suite.py` builds the suite's home from `empty_home.changes`, and `testing_doctrine.md`
  version 2.12.0 states the end-to-end exception. `tests/e2e/` holds `fetch_drivers.py` and no test.
  - **The layer-5 bullet.** "Both are changes to shared core. Until the tool's lands … not the
    change's" is replaced by the dated reading of the core, and by what a missing-driver leg under the
    gate means now: the drivers were never fetched on that machine, or a browser updated past its
    cached driver (SDD § 11 R-4). Like QC-82's missing browser, either comes from the operator's
    installs, not from the change or the gate tool. The finding stays cited, as the record of the gap
    it was. One sentence says that ADR-0005's Consequences read the core of 2026-11-17 and this bullet
    is the current reading.
  - **The `motion.js` bullet.** Its last sentence said only the Safari leg could catch a parse error
    under the gate. It now says every leg can, and that whether any leg runs green under the gate's
    empty home, Safari's included, has not been measured, because `tests/e2e/` holds no test and the
    card's `Test command:` does not run it.
  - **ADR-0005 does not move.** It is Accepted, so it is not rewritten, and its decision has not
    changed, so no record supersedes it. Its "As read on 2026-11-17 neither has landed" is a dated
    reading that stays true as history, and its Dependence bullet on the gate tool's empty home now
    reads as met, while still saying what a core change that drops the entry would un-make. The
    Review Notes that record the not-landed state, RN-8, RN-11 and RN-12, stay, as history.
  - **Nothing here names which browsers a machine has.** Which of the four one machine has installed
    is the operator's, and these records take nothing about it.
  - **Checked while walking, no change.** The project card's `Test command:` now runs QC-62's three
    commands in the product root ahead of pytest, which meets the condition § 10's preamble states for
    a row to run; that sentence is general and stays. The header of version 14 and RN-23, which say
    nothing ran them yet, stay, as history.
  § 10 gains no row and loses none. No record moves. Nothing is left for the owner, so the companion
  is removed and this document is Settled. Nothing else was re-derived. *(re: the header; § 9)*
- **RN-25:** Version 16 folds the owner's answer to the twelfth companion's one item, and writes a
  new companion with two questions the fold leaves open — *because* the owner raised the item and
  answered it with a ruling (`products/tracker18/docs/trail/architecture/cycle-12.md` § 3.1), and the
  ruling's third part left this record to measure whether Edge's image sets up without trouble on
  Apple-silicon Macs.
  - **The measurement, 2026-11-20.** On an Apple-silicon Mac whose container runtime is a Linux arm64
    machine that runs amd64 images through emulation: `selenium/standalone-edge` is published for
    amd64 only; Edge 156.0.4314.58 opened no session as shipped or with the usual flags, and opened
    one only in single-process mode with the sandbox off; and a static page of 1,000 boxes loaded in
    277 ms to 1,338 ms, against 8 ms to 13 ms in the native arm64 Chrome 157.0.8103.38 and Firefox
    159.0.1 images. So Edge does not set up without trouble, and by the ruling it is dropped from the
    suite and the supported browsers. ADR-0008 gives the full reading.
  - **ADR-0005 is superseded, not rewritten.** Its Status line alone changes, to
    `Superseded by ADR-0008`. ADR-0008 is Proposed, because the two open questions below land in it.
  - **What moves, each on this authorization and ADR-0008.** B-4 names the images and the container
    runtime in place of the drivers and the installed browsers. QC-39's trace moves to ADR-0008, and
    its rule does not change. QC-40 says how each browser's advisories are met now, and that the
    images can trail the vendor. QC-74 adds an image and the runtime to what a swap touches, and drops
    `fetch_drivers.py`. QC-76 forbids a pull during a run and keeps `SE_OFFLINE` for the Safari leg
    only. QC-79, QC-80 and QC-84 name three browsers, not four. QC-82 says what a browser that cannot
    start is for each leg. § 9's layer-5 row and its two layer-5 bullets are rewritten, and its
    `motion.js` bullet says the gate's reach is open. § 10's preamble names the image pull. The
    carry rule in the header section names ADR-0008.
  - **QC-86 is new, and it is derived, not decided.** The tracker answers only on `127.0.0.1` and
    refuses another `Host` (tracker17's QC-30 and QC-31). A browser in a container that opened it by
    the runtime's name for the host would be refused, as measured: that name reaches a loopback-only
    server on the Mac, and host networking does not. Any harness has to keep both rules intact, so
    QC-86 states that and leaves the way across to `development-design`. § 10 gains its row.
  - **Two questions go to the owner, not into the records.** How the images are named and kept
    current, given NFR-11's "current on the day" and C-8's exact versions: measured on 2026-11-20, the
    newest stable Chrome image trailed two of Chrome's Stable updates. And how the layer reaches the
    container runtime, which the house rule's end-to-end exception does not name, from the gate tool's
    empty home, where Podman's client found no machine. Each has more than one defensible answer and
    shapes what the suite proves, so neither is drafted into the records.
  - **The upstream documents still name Edge and the machine installs.** The PRD, the SRS, the SDD,
    the FDR and the UXD are Settled and unchanged. The ruling outranks them, and it says their
    narrowing is raised on their own companions. These records name none of those companions.
  - **§ 8 does not move.** The product's evidence for its gate environment has not changed: no CI
    configuration, the same languages. The gates still run on the owner's Mac, which now needs a
    container runtime for layer 5.
  § 10 gains one row, QC-86's, and loses none. This document is Draft, because the companion is open.
  Nothing else was re-derived. *(re: the header; B-4; QC-39, QC-40, QC-74, QC-76, QC-79, QC-80,
  QC-82, QC-84, QC-86; § 9; § 10; ADR-0005; ADR-0008)*
- **RN-26:** Version 17 folds the owner's-seat answer to the thirteenth companion's item 1.1 and
  rewrites the companion with the one item still open, § 1.2 — *because* the item was answered in
  the owner's seat with option (c), with the base pinned
  (`products/tracker18/docs/trail/architecture/cycle-13.md` § 1.1; the reasoning is
  `products/tracker18/docs/trail/architecture/self_answer-22.md` § 1.1). The SRS at version 4, the
  SDD at version 4 and the FDR at version 3 were written from the same answer before this run, and
  each says the same, so the fold also follows them.
  - **ADR-0008 takes the answer and stays Proposed.** It is still Proposed, so it is revised, not
    superseded. Its Decision names the images built on the machine, and its title changes with it.
    Its file keeps the name it was filed under, because permanent trail files cite that path. Its
    *Alternatives ruled out* gains options (a) and (b) with the reasons the answer gives. Its count
    of the vendors' releases is corrected, as check 7 of the reasoning reports: Chrome Stable moved
    three times after Selenium's newest image, the last time to 158.0.8127.36 on 2026-11-17, and
    Firefox moved to 160.0.1 the same day. Its *Dependence* gains the two vendors' Linux package
    repositories, Chrome for Testing, geckodriver's releases and the base image's publisher, and
    Selenium's images become one candidate base. It still waits on § 1.2.
  - **What moves, each on this authorization and ADR-0008.** B-4 names the build and its sources. The
    base image is a declared dependency, so QC-39 fixes its tag and gains a layer-6 check. The
    browsers and their drivers stay outside C-8, as SRS § 5.3 at version 4 says. QC-40 says how the
    browsers' advisories are met by a rebuild, and puts the base images under its review. QC-74 adds
    the build definitions and the base to what a swap touches. QC-82 says an image not built, not a
    missing one. § 8's pointer to the setup steps names FDR R-202 and R-203 in place of R-201, which
    the FDR withdrew. § 9's layer-5 row and its bullet on where layer 5 runs say built, and that
    bullet no longer says the SDD still bounds the layer by the vendors' install pages, because the
    SDD at version 4 states the container bound. § 10's preamble names the image build.
  - **QC-87 is new, and it realizes the answer, not a call of this seat's.** The answer and SDD § 4
    RT-4 both say the build installs from the vendor's signed repository and fails, keeping the
    previous image, when it cannot pair a driver. QC-87 makes both checkable. The signature half is a
    walk of the build definitions. The pairing half is a review, argued in its own tail, because no
    test may run a build that needs the network.
  - **QC-76's Safari clause moves on a new upstream sentence.** It had the Safari leg set the driver
    manager's `SE_OFFLINE`. The SDD at version 4 says the driver manager and its offline switch leave
    the design (SDD § 4 RT-4; SDD RN-4). Selenium's bindings run the driver manager only to find a
    driver they were not handed, so the one way for it to leave is for the Safari leg to hand
    Selenium `safaridriver`'s path. Any architect reading the SDD would derive the same, so the entry
    states it and its layer-6 walk checks for the path, in place of the switch. The network-off run
    still catches a fetch.
  - **The companion keeps § 1.2 unchanged.** It was not answered, and the answer to § 1.1 does not
    reach it: the build runs at setup, with the operator's own runtime client and home. The SDD's
    Open Questions cite it by that number.
  § 10 gains one row, QC-87's, and QC-39's row names the base tag. This document stays Draft, because
  the companion is open. Nothing else was re-derived. *(re: the header; B-4; QC-39, QC-40, QC-74,
  QC-76, QC-82, QC-87; § 8; § 9; § 10; ADR-0008)*
- **RN-27:** Version 18 folds the owner's answer to the fourteenth companion's one item and removes
  the companion — *because* the owner answered § 1.2 with option (b)
  (`products/tracker18/docs/trail/architecture/cycle-14.md` § 1.2). The answer matches the draft
  written in the owner's seat (`products/tracker18/docs/trail/architecture/self_answer-24.md` § 1.2),
  which the owner did not otherwise amend.
  - **ADR-0008 takes the answer and is Accepted.** It was Proposed, so it is revised, not superseded.
    Its Context gives the empty-home measurements, its Decision gains the one-socket bullet, and its
    *Alternatives ruled out* gains options (a) and (c) with the reasons the item gave. Its
    Consequences say the house rule has to widen in shared core, with the wording trap on the owner's
    Mac, and which machines must make a socket. Its *Dependence* on the container runtime adds the
    socket. Nothing in it waits on the owner, so it is Accepted. Its Consequences also stop saying the
    PRD and the UXD still name Edge: the PRD at version 4 and the UXD at version 3 dropped it.
  - **QC-88 is new, and it realizes the answer, not a call of this seat's.** The answer fixes the
    socket and leaves the empty home alone, so a harness that reaches the runtime any other way breaks
    it, and that break preserves every behaviour on a machine where the other way happens to work.
    Hence a layer-6 walk and the commit-time isolation check. The `podman` client is named because,
    measured on 2026-11-20, it found no machine with an empty home: it finds its machine through the
    home, not through `DOCKER_HOST`. That a leg with no socket fails naming `DOCKER_HOST` is QC-82's
    no-skip rule made specific to this cause; the harness test checks it. How the harness speaks to
    the socket, through Python's standard library or a client that honours `DOCKER_HOST`, is left to
    `development-design`: two architects could pick either, and the answer fixed neither. Cleaning up
    containers between runs is not an entry, because nothing upstream states it.
  - **What else moves, each on this authorization and ADR-0008.** B-4 says the runtime is reached
    during a run only through QC-88's socket. § 9's `motion.js` bullet says the legs reach the runtime
    through that socket under the gate, not that the reach is open. § 9's second layer-5 bullet says
    both of layer 5's reads rest on the owner's calls, that the widening is shared core's and not yet
    in the pinned core, and what the empty home does. § 10 gains QC-88's row.
  - **Three moves this answer owes sit outside these records.** The testing rule's widened exception
    is shared core's, raised against it and not written here. The SDD's Open Questions still say the
    question waits on the owner, which is the CTO's to fold. The answer says a machine with no such
    socket makes one and the instructions say how: that is behaviour, the FDR's (FDR RN-14 already
    says such a step reaches it as a new item), and the Principal PM's. QC-88 names that step only
    once the instructions carry it.
  - **§ 8 does not move.** The gates still run on the owner's Mac, where the socket was measured.
  § 10 gains one row, QC-88's, and loses none. Nothing is left for the owner, so the companion is
  removed and this document is Settled. Nothing else was re-derived. *(re: the header; B-4; QC-88;
  § 9; § 10; ADR-0008)*
- **RN-28:** Version 19 folds the owner's answer to the fifteenth companion's one item, and writes
  a new companion with two choices the answer's words reach beyond the item — *because* the owner
  raised the item and answered it with option (a)
  (`products/tracker18/docs/trail/architecture/cycle-15.md` § 3.1). This run checked the claims the
  item rests on against the files.
  - **What the files say.** `tests/timed_run.py`'s `main` and each of its measurements default their
    `timer` to `time.perf_counter`. In `tests/integration/test_timed_run.py`, four tests call `main`
    with no timer, at lines 90, 221, 502 and 803, and each asserts `"over" not in report`: those four
    run the real measurement and fail on a slow machine. Every other call in the file hands in a
    timer of the test's own, and no other test module calls the harness. The card's `Test command:`
    runs pytest over `products/tracker18/tests/`, so the four run at every gate it runs.
    *Corrected at version 22* (`products/tracker18/docs/trail/architecture/cycle-18.md` § 3.1): the
    first sentence was wrong when it was written. At this version the harness already had seventeen
    functions named `main`, `measure_…` or `timed_…`, and only five of them default `timer`; the
    rest take it with no default. The rest of the bullet stands. RN-31 says what changed.
  - **QC-48 is restated, not carried.** tracker17's QC-48 names only `python3 tests/timed_run.py`
    exiting 0, and § 10 already gated it at `development-implementation`. What it lacked was a rule
    that kept the measurement out of the suite, and a carried entry cannot gain one, so QC-48 moves
    into § 5 under its own ID with the answer's two sentences: the measurement runs in no gate the
    card runs, and the suite's tests of the harness check its logic with a timer handed in. The
    walk realizes the second. It is narrow on purpose: a call into the harness with no timer is the
    one way the four tests read the clock, and an AST walk can name it. "No test asserts a speed"
    in general is left a review, argued in the entry's tail. QC-48's obligation and its numbers do
    not change.
  - **The test change is the delivery tier's.** These records say where the measurement runs; the
    four tests still run it until a change takes it out of them, and that change writes the walk. A
    layer-6 walk is written with the change that first builds what it checks (§ 9).
  - **No record.** Moving a check's gate is cheap to reverse and fails the hard-to-reverse gate, as
    RN-23 found for QC-62's rows.
  - **Drafted for the owner: QC-80 (companion item 2.1).** The answer says no test in the suite
    asserts a speed, and gives as its reason that a loaded machine fails a finished change. QC-80's
    1-second load test is a speed bar too, gated at the suite in § 10, and the containers its two
    legs run in load the same machine. It is not run yet, because `tests/e2e/` holds no test and the
    card leaves that folder out, so nothing has halted on it. The item named only QC-48, so whether
    the answer reaches QC-80 is a reading, and this run drafts the literal one: QC-80's measurement
    is gated like QC-48's, and how the card's run leaves its test out is `development-design`'s. SDD
    § 6 S-1 names the test as part of `first-board`'s bar, which a slice meets at its implementation,
    so the draft keeps the test and moves only where it is gated.
  - **Drafted for the owner: the fresh-clone wait bounds (companion item 2.2).** The item's evidence
    names failures in the fresh-clone tests too, on the same loaded machine, and the answer does not
    speak of them. `tests/integration/test_fresh_clone.py` bounds how long it waits: a stand-in
    tracker's first line within 4 seconds, the README run's within 600, a stop within 10, and one
    test's whole run within 19. Those bound a wait, not the tracker's speed, so this run drafts that
    the answer does not reach them, and QC-48 says so. Raising a bound is the delivery tier's,
    because no entry here sets one and the test verifies no QC (RN-14). *Amended at version 20*
    (`products/tracker18/docs/trail/architecture/cycle-16.md` § 2.2): the bound being too tight is
    not a maybe. The fresh-clone tests are among the failures at the three seal halts the item
    names, and the instance finding of 2026-11-21 names the 4-second stand-in deadline
    (`STAND_IN_DEADLINE_SECONDS`) as not yet raised. With the timed run out of the suite, the
    fresh-clone bounds are what is left to halt a seal on load, so raising the one that failed is
    owed now. § 9's bullet is unchanged, and that does not mean the bounds are fine as they stand.
  - **Found while walking, fixed in place.** The FDR at version 5 states the instructions' step for
    making a socket as R-204, so QC-88's trace names it. QC-88's text is unchanged: it names the step
    once the instructions carry it, and `README.md` does not yet. The pinned
    `testing_doctrine.md` is still version 2.12.0 with no container runtime in its end-to-end
    exception, so § 9's second layer-5 bullet stands.
  § 10 gains one row, QC-48's walk, and QC-80's row moves to `development-implementation`. This
  document is Draft, because the companion is open. Nothing else was re-derived. *(re: the header;
  § 5 QC-48, QC-80; § 9; § 10; QC-88)*
- **RN-29:** Version 20 folds the two choices to confirm in the sixteenth companion and removes the
  companion (`products/tracker18/docs/trail/architecture/cycle-16.md`; the reasoning is
  `products/tracker18/docs/trail/architecture/self_answer-27.md`). Both were confirmed, each with one
  addition.
  - **2.1, confirmed with addition.** "No test in the suite asserts a speed" reaches QC-80: its test
    fails when the board loads later than 1 second, and its Chrome and Firefox containers and its
    Safari leg all run on the machine the seal loads. QC-80 stays gated at
    `development-implementation` as version 19 drafted it. The addition is the order, and QC-80's
    tail now carries it: the card's end-to-end run joins once `tests/e2e/` holds a test, and the
    change that writes the load test writes that folder's first tests (SDD § 6 S-1), so the
    exclusion lands in that change, never after it, as QC-48's walk lands with the change that
    takes the measurement out of `tests/integration/test_timed_run.py`. The check is
    `development-design`'s review of that change, the review § 10's closing paragraph already names
    for durations. It is a review and not a command because nothing can check an exclusion before
    the test it excludes exists.
  - **2.2, confirmed with addition.** A bound on how long a test waits is not a speed bar, and the
    owner's answer did not decide it: the instance finding of 2026-11-21 names "a speed bar or a
    fixed deadline" as two things and says the fresh-clone check's 4-second deadline "is not yet
    raised". QC-48's last sentence and § 9's fresh-clone bullet stay as drafted. The addition is
    folded into RN-28's 2.2 bullet: raising that bound in the test is owed now. No constraint is
    added. No input states a rule for wait bounds, a scanner cannot tell a bound that load reaches
    from one it does not, and the general rule is the one the finding leaves to the owner of the
    machinery.
  - **No record.** Neither answer is hard to reverse: one says where a check runs, the other says
    what an entry does not reach.
  § 10 is unchanged: QC-80's row already reads `development-implementation`, on the owner's machine.
  Nothing is left unresolved, so the companion is removed and this document is Settled. Nothing
  else was re-derived. *(re: the header; § 5 QC-80; RN-28)*
- **RN-30:** Version 21 folds the seventeenth companion's one item and removes the companion —
  *because* the PM raised from downstream that QC-1 did not place `images/`, and a
  `companion-self-answer` run confirmed the draft in the owner's seat with three additions
  (`products/tracker18/docs/trail/architecture/cycle-17.md` § 3.1; the reasoning is
  `products/tracker18/docs/trail/architecture/self_answer-28.md` § 3.1). QC-1's "No other top-level
  code part exists" was false while the folder sat unplaced, so the item is a correction. This run
  checked what the answer rests on against the files: `images/` holds `build.sh`,
  `chrome/Dockerfile` and `firefox/Dockerfile` and nothing else; the source walk's
  `_SKIPPED_ROOT_FOLDERS` in `tests/conftest.py` holds only `tests`, `.behave` and `.venv`; and
  `tests/architecture/test_image_definitions.py` holds the two tests the answer names.
  - **QC-1 places `images/`** the way it places `.behave/`, and its trace gains SDD § 3's units
    paragraph, which at version 7 says the same (SDD RN-30). The two records now agree.
  - **No new test.** A Python module under `images/` already fails the root listing test as a seventh
    part, and the build definitions are held by the image-definition tests. QC-1's *verified by* says
    both. A file there that is neither Python nor a build definition fails no test, and QC-1 holds it
    as a review at `development-design`, the one case the answer leaves to review.
  - **The shell file's gate.** The card's `Languages:` now names `Shell`, so the shell packet governs
    `images/build.sh`. § 9's *Outside the layers* bullet names its parse gate, `bash -n
    images/build.sh`, the way it names the Python compile gate, with no § 10 row. It is not added to
    the card's `Test command:`, which matches SDD RN-30.
  - **No record.** Placing a folder of setup tooling is cheap to reverse. ADR-0008 names the build
    definitions without a path and stays true, and so do QC-39 and QC-87, the entries that hold
    them.
  § 10 is unchanged: QC-1's row already runs `pytest tests/`, which collects both tests. Nothing is
  left unresolved, so the companion is removed and this document stays Settled. Nothing else was
  re-derived. *(re: the header; QC-1; § 9)*
- **RN-31:** Version 22 folds the eighteenth companion's one item and removes the companion —
  *because* the PM raised from downstream that QC-48's layer-6 clause overstated its reason, and a
  `companion-self-answer` run confirmed the draft in the owner's seat with two additions
  (`products/tracker18/docs/trail/architecture/cycle-18.md` § 3.1; the reasoning is
  `products/tracker18/docs/trail/architecture/self_answer-29.md` § 3.1). The clause said every
  harness function it names defaults its timer. This run measured `tests/timed_run.py` again:
  seventeen functions named `main`, `measure_…` or `timed_…` take `timer`, and five of them give it a
  default. The item is a correction.
  - **QC-48's reason now names no count.** It says that some of the functions default `timer` and
    the rest take it with no default, so a call that hands in no timer either reads the machine's
    clock or fails. A count would go false the next time a measurement is added, and QC-48 itself
    says a change that adds a listed action adds it to the run. The walk's rule does not depend on
    which functions have a default, and now its reason does not either.
  - **The walk's own module is not named.** No such module exists yet: QC-48 already says the walk
    is written with the change that takes the measurement out of
    `tests/integration/test_timed_run.py`, and where it lives is that change's design.
  - **RN-28 stays as history.** Its *What the files say* bullet made the same claim, and it was
    already false at version 19. The bullet is marked corrected, the way its 2.2 bullet carries an
    *Amended at version 20* note, so a reader who checks QC-48 against RN-28 does not find the old
    reason confirmed there.
  - **A test that hands in the clock itself** passes the walk. QC-48's review sentence at
    `development-design` already covers it, and nothing is added for it.
  - **No record.** The reason a check gives is cheap to correct, and no ADR states it.
  § 10 is unchanged: QC-48's layer-6 row names the walk, not its reason. Nothing is left unresolved,
  so the companion is removed and this document stays Settled. Nothing else was re-derived.
  *(re: the header; § 5 QC-48; RN-28)*

- **RN-32:** Version 23 folds the nineteenth companion's one item and removes the companion —
  *because* the PM raised from downstream that QC-48's *verified by* still called the layer-6 walk
  owed and said four tests run the timed run, and a `companion-self-answer` run confirmed the draft
  in the owner's seat with one addition (`products/tracker18/docs/trail/architecture/cycle-19.md`
  § 3.1; the reasoning is `products/tracker18/docs/trail/architecture/self_answer-30.md` § 3.1). The
  change that takes the measurement out of `tests/integration/test_timed_run.py` has landed. This run
  checked the tree: `tests/architecture/test_harness_timers.py` holds
  `test_no_test_in_the_suite_calls_the_harness_with_no_timer`, and no call in
  `tests/integration/test_timed_run.py` reads `harness.main(tmp_path)`. The item is a correction.
  - **QC-48's one sentence is replaced with the draft.** "The walk is written with the change that
    takes the measurement out of …, whose four tests at lines 90, 221, 502 and 803 run it today" now
    reads "The walk is `tests/architecture/test_harness_timers.py`, and no test the suite runs calls
    the harness with no timer." The line numbers go with it. The answer speaks of "the clause's last
    two sentences" for the two halves the item named, which sit in that one sentence. The review at
    `development-design` that follows it, the walk's rule and its reason stay as written, as the item
    said.
  - **§ 10's QC-48 row names no module.** No § 10 row names a test module, and QC-1's row does not
    name `tests/architecture/test_image_definitions.py`, which QC-1's clause names. The row is
    unchanged.
  - **RN-28 and RN-31 stay as history, with no correction mark.** RN-28's "the four tests still run
    it" and RN-31's "No such module exists yet" were true when written, unlike RN-28's *What the files
    say* bullet, which was wrong when written and is marked corrected.
  - **No record.** Replacing a pointer to an owed check with a pointer to the check that exists is
    cheap to reverse, and no ADR states either.
  Nothing is left unresolved, so the companion is removed and this document stays Settled. Nothing
  else was re-derived.
  *(re: the header; § 5 QC-48; RN-28; RN-31)*

- **RN-33:** Version 24 folds the twentieth companion's four items and removes the companion —
  *because* the PM raised from downstream that four sentences still said `tests/e2e/` holds no test
  or that the card leaves its run out, and a `companion-self-answer` run confirmed all four drafts
  in the owner's seat, three of them with additions
  (`products/tracker18/docs/trail/architecture/cycle-20.md` §§ 3.1 to 3.4; the reasoning is
  `products/tracker18/docs/trail/architecture/self_answer-31.md` §§ 3.1 to 3.4). This run checked
  the tree: `tests/e2e/test_smoke.py` holds `test_the_first_page_opens`, which opens `/`, asserts
  the page opened and the driver named a release, and relies on no script; the card's
  `Test command:` ends with
  `uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/`;
  `web/surface/` holds `.gitkeep` alone; and no test under
  `tests/` is QC-84's departing-mark test. All four items are corrections.
  - **3.1, § 9's *no layer 1 to 4* bullet.** Its last sentence is replaced with the draft and the
    three additions: the dated reading of 2026-11-22, with Chrome and Firefox green under the gate;
    Safari's leg not measured, because its session did not start; and the parse error not measured,
    because neither `motion.js` nor the departing-mark test exists yet. The bullet's earlier "what
    fails is QC-84's departing-mark test" stays. It is a rule about that test, not a claim that the
    test exists.
  - **3.2, § 9's *Layer 5 reads the machine in two ways* bullet.** "No run under the gate tool itself
    has been measured" is replaced with that run, written whole, as the answer asked. This run adds
    one precision: pytest reported Safari's case as an error in the fixture that starts the browser,
    not as a failed assertion, so a reader who sees one error in that run's summary finds it here.
    The leg still fails and does not skip, which is what QC-82 asks. The 2026-11-20 socket reading
    and the Linux sentence stay as they stand, and the new sentence names no socket.
  - **3.3, § 10's opening.** The two sentences are replaced with the draft and the two additions:
    QC-80's row is named as the one `pytest tests/e2e/` row the card's run does not gate, and "each
    browser" is read as each one the machine can drive. This run adds one sentence: where no
    container runtime answers, the Chrome and Firefox legs fail rather than drop out, which § 9's
    *Layer 5 runs on fewer systems* bullet and QC-82 already say, so "can drive" is not read as a
    leg that quietly goes missing. The old reason, that a pytest run collecting nothing fails every
    seal, goes with the sentences.
  - **3.4, QC-80's *verified by*.** The clause is replaced with the draft, and its pointer to § 10's
    opening goes. The rule, its "never after it" and its review at `development-design` stay.
    QC-80's trace gains cycle 20 § 3.4 and this note.
  - **The notes that said the folder was empty stay as history.** RN-23, RN-24, RN-28 and RN-29 each
    say `tests/e2e/` held no test, or that the card's end-to-end run would join once it did. Each was
    true when written, so none is marked corrected.
  - **No record.** Which sentence says what has been measured, and which runs the card makes, is
    cheap to correct, and no ADR states either. ADR-0008 says nothing about whether `tests/e2e/`
    holds a test.
  § 10's table is unchanged: QC-80's row already reads `development-implementation`, on the owner's
  machine, and no row's command moves. Nothing is left unresolved, so the companion is removed and
  this document stays Settled. Nothing else was re-derived.
  *(re: the header; § 5 QC-80; § 9; § 10; RN-23; RN-24; RN-28; RN-29)*

- **RN-34:** Version 25 folds the twenty-first companion's one item and removes the companion —
  *because* the PM raised from downstream that two § 9 sentences said Safari's remote automation is
  off on the owner's Mac, and later on 2026-11-22 it was on. A `companion-self-answer` run confirmed
  the draft in the owner's seat, with three additions
  (`products/tracker18/docs/trail/architecture/cycle-21.md` § 3.1; the reasoning is
  `products/tracker18/docs/trail/architecture/self_answer-32.md` § 3.1). The measurements cited are
  the PM's and the stand-in's, not the owner's: the card's whole `Test command:`, run outside the gate
  tool in a disposable clone at `f49cea3d`, exited 0 with 3 passed in its end-to-end run, and
  Safari's leg alone, run the same way at `b32cdce3`, passed; both printed `Safari release: 26.6.2`.
  This run did not re-run either. The item is a correction.
  - **§ 9's *no layer 1 to 4* bullet.** "Safari's leg under the gate is not measured" stays. Its
    reason, that the session did not start because the setting is off, goes: the leg is unmeasured
    under the gate now only because nothing has run it there since the setting was turned on. The
    gate run's failure is left to the second bullet, so the two bullets do not tell it twice.
  - **§ 9's *Layer 5 reads the machine in two ways* bullet.** The gate run of 2026-11-22 stays the
    record of that run, and its Safari failure is now said to be because the setting was off at the
    time. The two later runs outside the gate tool are added, and the bullet says that Safari's leg
    under the gate tool's empty home is still not measured.
  - **The setting is written as a dated reading.** It belongs to the machine, and the owner can turn
    it off again. A present-tense sentence about it is how these two went false, so neither bullet
    now says "is on" or "is off". What follows when it is off needs no new sentence: QC-82 already
    says Safari's leg fails and does not skip, and the second bullet points at it.
  - **No other sentence moves.** QC-82's "its driver not turned on" is a rule, not a reading, and
    stays. ADR-0005 and ADR-0008 say `safaridriver --enable` turns the setting on, and that stays
    true. RN-33's "Safari's leg not measured, because its session did not start" was true when
    written and stays as history.
  - **No record.** Which sentence says what a machine's setting was, and when, is cheap to correct,
    and no ADR states the setting's state.
  § 10's table is unchanged: no row's command moves. Nothing is left unresolved, so the companion is
  removed and this document stays Settled. Nothing else was re-derived.
  *(re: the header; § 9; RN-33)*

- **RN-35:** Version 26 folds the twenty-second companion's one item and removes the companion —
  *because* the PM raised from downstream, on 2026-11-23, the owner's ruling of that day, "Use
  WebKit.", and recorded it in the item's answer slot, quoting the owner
  (`products/tracker18/docs/trail/architecture/cycle-22.md` § 3.1). The slot carries neither the
  owner's-answer mark nor the stand-in mark, so this document cites it as the owner's ruling as the
  PM recorded it, the form the PRD, the SRS, the SDD and the FDR use. The PRD at version 5, the SRS
  at version 5, the SDD at version 8 and the FDR at version 6 had already folded it, so every
  sentence below has a new upstream sentence behind it. The item asked this fold to draft four
  points as choices to confirm: which library and pin, where the leg runs, what its release line
  names, and how ADR-0003's dependence is checked. None reaches the owner, because the SRS and the
  SDD settled all four after the item was written (SRS RN-23; SDD RN-33), and this run records
  them rather than re-deciding them.
  - **A new record, not an edit.** ADR-0008 is Accepted, so it is not rewritten. ADR-0009 supersedes
    it whole and restates its Chrome and Firefox legs unchanged, so that one record in force states
    all three legs. ADR-0008's Status line alone changes. ADR-0003 is not superseded: its decision
    and its *Dependence* stay true, and ADR-0009 § Consequences says what the gate no longer shows
    and why that is a decision (SDD RN-33). ADR-0004's "Chrome, Edge and Safari" and ADR-0001's
    "Edge, Firefox and Safari" are the record of what was decided then, and no record moves for them.
  - **What moves, each on this authorization and ADR-0009.** B-4 names the WebKit build, how it is
    fetched and the Linux system libraries, and says the build is fixed through the `playwright`
    pin (SRS § 5.3; SDD § 4 RT-4). QC-39 adds `playwright` to the suite's set. QC-74 names the one
    port and the two adapters, which SDD § 4 TS-1 cites it for. QC-76 drops the Safari driver path
    and forbids a test that runs Playwright's install. QC-82 names the WebKit failure and its
    release line, and its walk loses the Safari exception, because no leg is conditional on the
    machine (SRS NFR-11; FDR R-208). QC-84's second-press check reads Chrome and WebKit, as SDD
    § 11 R-1 does. QC-79, QC-80, QC-86, QC-87 and QC-88 trace to ADR-0009 in place of ADR-0008,
    with nothing else in them changed. QC-80 says three legs.
  - **One improvement beyond a direct reading.** QC-40 now holds the WebKit build to tracker17's
    QC-40, as it already held the Chromium build `.behave/`'s Playwright installs, and its review
    reads the WebKit line's Playwright release against Playwright's releases since. No upstream
    sentence says so. Any architect reading QC-40 would derive the same: a browser build that
    arrives with a pinned library is a package that library's pin fixes, and the audit command does
    not reach it. Safari's advisories leave the entry, because no leg drives Safari.
  - **§ 9.** The layer-5 row names the two libraries and the WebKit build. The *fewer systems*
    bullet gives the WebKit leg's bound, which is the pin's support list, with the reading of
    2026-11-23 dated. The *reads the machine* bullet says the WebKit leg reads Playwright's folder on
    the pinned rule's own ground (`testing_doctrine.md` version 2.12.0), so it asks nothing of shared
    core. The Safari readings of 2026-11-20 and 2026-11-22 stay, as the item asked, marked as the
    record of those runs. The *no layer 1 to 4* bullet says the WebKit leg is not measured, because
    `tests/e2e/` holds no WebKit adapter as read on 2026-11-23.
  - **§ 10.** The preamble names the WebKit leg and its install, and QC-82's row says what it checks
    now. No row's command moves.
  - **RN-6 is history.** Its sentence that the starter's Chromium "is the kind of engine build SRS
    NFR-11 and ADR-0005 turned down" was true when written. The end-to-end layer now drives one
    engine build, WebKit, which NFR-11 at version 5 names. The starter's Chromium is still not one
    NFR-11 names, so § 9's Behave paragraph stands, and a Behave scenario is still no evidence for
    the browser bar.
  - **The harness does not meet these entries yet.** As read on 2026-11-23, `pyproject.toml` pins no
    `playwright` and `tests/e2e/` holds the Safari leg. The layer-6 walks of QC-76 and QC-82 that
    check the Safari leg follow these entries in the change that adds the WebKit adapter.
  Nothing is left unresolved, so the companion is removed and this document stays Settled. Nothing
  else was re-derived.
  *(re: the header; the carry rule; B-4; QC-39, QC-40, QC-74, QC-76, QC-79, QC-80, QC-82, QC-84,
  QC-86, QC-87, QC-88; § 9; § 10; RN-6; ADR-0009)*

- **RN-36:** Version 27 folds the twenty-third companion's two items and removes the companion —
  *because* the PM raised both from downstream on 2026-11-23, and a `companion-self-answer` run
  answered both in the owner's seat (`products/tracker18/docs/trail/architecture/cycle-23.md` §§ 3.1
  and 3.2; the reasoning is `products/tracker18/docs/trail/architecture/self_answer-34.md` §§ 3.1 and
  3.2). Each slot ends `(stand-in answer, not the owner's)`, so this document cites both as a
  stand-in's answers and never as the owner's. The readings of the WebKit build cited below are the
  PM's and the stand-in's; this run re-ran none of them.
  - **No record moves.** ADR-0009 is Accepted, so it is not rewritten, and no decision in it moves:
    the library, the build fetched at setup and the pin stand. A superseding record for either item
    alone fails the significance test, because nothing hard to reverse is decided and nothing is
    traded. The next record that supersedes ADR-0009 for a real decision carries three things from
    this fold: the pointer-press dependence, QC-89 in its *Binds*, and the corrected count of § 9.
  - **Item 3.1, the missed presses.** QC-89 is new: every leg clicks with its own library's
    pointer press, behind QC-74's one port, and no dispatched event, forced click, key or clicking
    script stands in for a press. A dispatched click would turn the WebKit leg green and make it
    check a different act from the other two legs, which breaks SRS § 8's first rule while reading
    green, and it skips the hit-testing where a page of depth and 3D transforms is likeliest to
    differ between engines. It would also empty the departing-mark test's reading of whether a
    button holds focus on a click (ADR-0009 § Consequences; SDD Open Questions). QC-82 is restated:
    a browser whose pointer press does not reach the page has not started; the start press runs in
    every leg; the failure names the fault once; a relaunch has a fixed limit the leg's line prints,
    and no test is ever run again. The limit, and whether a fresh launch clears the fault, are the
    change design's to set and measure. § 9 gains the *pointer press* bullet, which states the
    dependence ADR-0009's *Dependence* does not name and dates its readings.
    *Corrected at version 29* (`products/tracker18/docs/trail/architecture/cycle-25.md` § 2.1): "a browser
    whose pointer press does not reach the page" was looser than § 9's measurement when it was
    written, because in the measured fault the press reached the page and missed its button. QC-82
    now says the press does not reach the button it was aimed at. The rest of the bullet stands.
    RN-38 says what changed.
  - **Item 3.2, the count.** The corrected sentence goes into § 9's layer-5 notes in SRS § 8's
    words, "drives a browser", as SDD § 4 TS-1 at version 9 puts them, not the item's "opens a
    page", so three documents say it one way. ADR-0009 § Decision's line stays as written: it was
    true on the day the record was accepted, as ADR-0009 treats ADR-0004's line on Edge.
  - **Improvements beyond a direct reading of the answers.** QC-89's walk names what it fails on and
    leaves `pages.py`'s dispatched `input` and `change` events outside it, and its keyboard sentence
    keeps a test of the keyboard from reading as a forbidden key press; the answer named the walk
    and not its cases. QC-82's verification gains the cases that check the new clauses: its walk
    fails on a marker, option or plugin that runs a test again, and its harness test fails on a
    missing number of launches and on a missed start press that skips, passes or fails unnamed. An
    entry with a clause no check reaches is not yet an entry, so each new clause gets one. § 10's
    QC-82 row says what it now checks, and QC-89 gets its row. The words of the missed-press failure
    are CONTENT's pattern for UX-S12's first form, a browser that did not start, and this document
    sets only what the line names.
  - **One sentence corrected in passing.** § 9's *no layer 1 to 4* bullet said `tests/e2e/` holds no
    WebKit adapter, as read on 2026-11-23. Later that day `tests/e2e/webkit.py` became the adapter,
    and `pyproject.toml` pins `playwright==1.65.2`. The bullet now says so, and that no run this
    document records measured the WebKit leg under the gate. RN-35's *harness does not meet these
    entries yet* was true when written and stays as history.
  - **A record of an edit to an accepted record.** On 2026-11-23, after ADR-0009 was accepted, a
    `development-implementation` run rewrote its *Consequences* bullet on the harness in place, in
    commit `a4e6a253`. The new text keeps the dated reading and is true. It is still the delivery
    tier editing a record this log never lets anyone rewrite, which the Principal Architect's seat
    exists to stop: a discrepancy found in a change comes back here and is recorded, never patched
    in the record. Nothing in the record is false, so no superseding record is written for it, and
    a second edit would only repeat the breach. The next record that supersedes ADR-0009 notes it.
  § 10 gains QC-89's row and QC-82's row moves. Nothing is left unresolved, so the companion is
  removed and this document stays Settled. Nothing else was re-derived.
  *(re: the header; QC-82; QC-89; § 9; § 10; RN-35; ADR-0009)*
- **RN-37:** Version 28 folds the twenty-fourth companion's one item and removes the companion —
  `products/tracker18/docs/trail/architecture/cycle-24.md` § 3.1, raised by the Architect on
  2026-11-24 and answered in the owner's seat by a stand-in, not the owner; the reasoning is
  `products/tracker18/docs/trail/architecture/self_answer-35.md` § 3.1.
  - **Item 3.1, where the number of launches is printed.** QC-82 at version 27 had the leg's line
    print its number of launches, and CONTENT at version 4 gave the release line no place for it, so
    the two could not both hold. The answer keeps QC-82's rule and moves CONTENT: a pass that took a
    second launch hides a fault unless the leg's line says so, the release line is the only line a
    passing leg prints, and a line of its own would break *one line per leg* and sit outside every
    form UX-S12 names. The CONTENT change was the Content Manager's, and CONTENT version 5 makes it:
    the release line reads "{Browser} release: {version}, {launches}", and a browser whose press
    missed on every launch names the count on its failure line. The fold here does what the answer
    asked and nothing else. QC-82 says which line is the leg's line in each way a leg ends, its
    harness test reads the count from those two lines only, and § 10's QC-82 row follows.
  - **Improvements beyond a direct reading of the answer.** The answer named "no image or no build"
    for a browser that failed before any press. QC-82 already names a third such failure, no
    container runtime, and it too makes no launch, so the entry lists all three and says "before any
    launch", CONTENT's words, for the answer's "before any press": a launch with a missed press is the
    failure-line case. The harness test gains one case the new clause needs, a leg that failed before
    any launch and prints a count, because an entry with a clause no check reaches is not yet an
    entry. QC-82 also says, in one sentence, that it sets what each line names and CONTENT writes its
    words, which RN-36 said only of the missed-press failure; the release line now has both halves,
    and a reader of QC-82 alone would not know the second lives elsewhere.
  - **No record moves.** ADR-0009 is Accepted and none of its decisions changes. The count is a
    property of the harness's report, not a decision that clears the three gates.
  Nothing is left unresolved, so the companion is removed and this document stays Settled. Nothing
  else was re-derived.
  *(re: the header; QC-82; § 10; RN-36; ADR-0009)*
- **RN-38:** Version 29 folds the twenty-fifth companion's two items and removes the companion —
  `products/tracker18/docs/trail/architecture/cycle-25.md` §§ 2.1 and 3.1. A `companion-self-answer` run
  raised item 2.1 and the PM raised item 3.1 from downstream, both on 2026-11-24, and a stand-in
  answered both in the owner's seat; the reasoning is `products/tracker18/docs/trail/architecture/self_answer-36.md`
  §§ 2.1 and 3.1. Each slot ends `(stand-in answer, not the owner's)`, so this document cites both
  as a stand-in's answers and never as the owner's.
  - **Item 2.1, where the missed press lands.** § 9's *pointer press* bullet records that in the
    measured fault the press reached the page, on the `html` element, and missed the button.
    QC-82's "does not reach the page" was looser than that, and a check built from it alone would
    pass in the fault QC-82 exists to fail. QC-82 now reads "A browser whose start press does not
    reach the button it was aimed at has not started either", in the words CONTENT version 6 and
    `StartPressMissed` use. § 9's bullet heading, and QC-82's trace that cites it, say the press is
    delivered "to the point it was aimed at", for the same reason. RN-36 is a Review Note and is
    not rewritten: its bullet gains a *Corrected at version 29* note, the form RN-28 carries, and
    the Version line's account of version 27 stays as history. QC-82's rule, its harness test and
    § 10's QC-82 row do not move, because `_press_reaches` in `tests/e2e/starting.py` already
    checks that the button received the press.
  - **Item 3.1, the browser libraries' stand-ins.** QC-64 is restated, not carried, so that it can
    say in one sentence that it reaches only the contracts `application/contracts.py` states; the
    answer asked for that sentence because the item showed a reader taking QC-64 wider. QC-90 is
    new and governs the stand-ins. Below layer 5 the testing doctrine allows a hand-written fake for
    a running process's handle only with a contract suite run against the real thing at layer 2,
    and § 9 places every run that starts a browser at layer 5, so the allowance cannot be met here
    and the stand-ins are checked mocks built from the pinned library's classes. Each adapter's unit
    tests may import its library to build them. QC-74 already allows that, because it forbids a
    library type only above the harness; the import walk is stricter than QC-74 and changes with
    QC-90. This run re-ran the answer's measurement of the checked mocks with the product's own
    environment, and it held. QC-90 starts unmet, and replacing `FakeDriver`, `FakeElement`,
    `FakePage` and the rest is the delivery tier's.
  - **QC-90's verification is part review.** The import walk is a machine check. The walk that
    would fail on a class an adapter is handed in place of a library object does not exist, and how
    it tells such a class is `development-design`'s to decide, as the answer says, so until it
    exists that half is a review at `development-design`.
  - **Improvements beyond a direct reading of the answers.** QC-82's trace also cites CONTENT
    version 6's line for a missed press, whose words QC-82 now uses. QC-90 names each adapter's
    unit-test module and the one library each may import, where the answer said "their own
    library", so the walk has one module and one library to check in each case. QC-64's restated
    text quotes the pinned `languages/python/testing.md` § Rules as it reads now, "live in a
    test-support module such as `tests/fakes.py`", because the words tracker17's QC-64 quoted have
    since moved; what the rule requires has not. Its verification names the copied walk and suites
    and claims none of tracker17's results, as the header's rule for a carried entry says. QC-64
    and QC-90 point at each other, so a reader of either finds the other.
  - **No record moves.** ADR-0009 is Accepted and none of its decisions changes. Neither the
    wording of a missed press nor the form of a unit test's double clears the three gates: each is
    cheap to reverse and trades nothing away.
  § 10 gains QC-90's row. Nothing is left unresolved, so the companion is removed and this document
  stays Settled. Nothing else was re-derived.
  *(re: the header; QC-64; QC-82; QC-90; § 9; § 10; RN-36; ADR-0009)*
