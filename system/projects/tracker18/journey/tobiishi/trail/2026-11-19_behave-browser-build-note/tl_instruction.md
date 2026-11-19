# Tech Lead instruction — 2026-11-19_behave-browser-build-note: a dated note on the Chromium build the `.behave/` pin installs

**Category:** nfdr
**Behaviour:** preserving
**Language resolution:** Python — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/python/README.md` opened; JavaScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/javascript/README.md` opened
**Product root:** `products/tracker18` — every product path below is relative to it. The one file this change adds sits outside the product root, at `system/projects/tracker18/docs/`, and its path is given from the worktree root.
**Scope:** add one dated note to the project's working records saying which Chromium build `playwright==1.65.1` installs and which Playwright release is the lowest whose Chromium carries both the 2026-11-11 and 2026-11-17 Chrome Critical fixes. No product file changes.

---

## Project layout

```
system/projects/tracker18/docs/
  <YYYY-MM-DD>_behave-browser-build.md     ← new (the date is the day the vendor feeds are read)
products/tracker18/                        ← unchanged: no file under it changes
  .behave/                                 ← unchanged: manifest, lock and scenarios byte-identical to base 62cf923
```

No parts table places anything here — the note is a project record outside the product root and holds no logic any part owns (`change_design.md §2`). The folder `system/projects/tracker18/docs/` exists already.

## TL Review Notes

Decisions that diverged from `change_design.md` / `change_spec.md` (each with its reason):

- **Task shape chosen: review-verified, not the preserving relocation block.** The change is `Behaviour: preserving`, but it moves no symbol: the one deliverable is a written note no test can assert, and the checks the spec names (byte-identity of `.behave/`, one added file, no product file changed) hold only while this change is built. The relocation shape's `Invariant gate` and no-red restructure body describe a code move, which this is not. The sanctioned shape for a deliverable no test asserts is `#### Deliverables verified by review`, so the task uses it. The existing suite stays the characterization contract and runs in the gate.
- **The design's §4 hint is carried in `What to build`, not in `#### Implement`.** The review-verified marker is exact text with no room for a `# Hint:` block, so the approach rides the task's `What to build`. Nothing the architect wrote is dropped. Written at the architect's altitude: where each fact is read from, and what counts as evidence a build carries a fix. No commands for the note's content are given.
- **Behaviours locked from the design's §3 and §4 as review criteria.** The design's section order, "the answer first", is a criterion, because the next station takes its target from the first thing it reads. The "a build carries a set only when a Chrome release line shows it" reading is a criterion too, with its fallback (the vendor does not say → the build is read as not carrying that set).
- **Acceptance checks made falsifiable and branch-relative.** The design's §5 names `62cf923` as the base in its commands. The criteria below use `git merge-base main HEAD` in its place, so a check never pins a SHA that outlives the change (the plan's rule on checks true only while this change is built). The two commands are the same reading.
- **Records-owed check: none.** Read `change_spec.md`, `change_design.md`, `docs/nfdr.md` § 1.2, § 2 QC-39 and QC-40, § 8 and § 10, `docs/SDD.md` § 3 and the ADR index. No two records contradict each other, and no record contradicts the design. The design's § *Records this change makes false* reads None, and the review found nothing to add.
- **QC-40's two audits are not a task here.** They belong to `development-security` and are stated as Invariants in the spec. The plan does not repeat them as a task, since they run against the finished branch, not against the note.
- **No behaviour added, removed or reordered.** The change is one file and one task, so there is no split, build sequence or placement to correct.

## Gate environment inputs

```json
{
  "languages": {"declared": ["python", "javascript"], "invoked": null},
  "ci": {"finding": "none",
         "inventory": "git ls-files | grep -iE '(^|/)(\\.github/workflows|\\.gitlab-ci|\\.circleci|Jenkinsfile|azure-pipelines|\\.travis|buildkite|bitbucket-pipelines)' | wc -l returned 0; git ls-files .github listed three issue templates (ISSUE_TEMPLATE/bug-report.yml, config.yml, feature-request.yml) and no workflow"},
  "decisions": {"override": null, "amd64": null},
  "candidates": [],
  "guest": null
}
```

### Task 1: The dated browser-build note (`system/projects/tracker18/docs/<YYYY-MM-DD>_behave-browser-build.md`)

**Dependencies:** None

**What to build:** one Markdown note, named for the day the vendor feeds are read, that the next station can take its target from without any other context. Its sections, in this order:

1. **The answer** — one or two sentences: the target Playwright release for the next station with its four-part Chromium build, or the sentence "no Playwright release carries both" with the newest release checked and its build.
2. **What the pin installs today** — the full four-part Chromium version `playwright==1.65.1` installs, with the vendor-feed URL and the quoted line it rests on.
3. **The lowest release that carries both fixes** — the release, its four-part Chromium build, the Playwright feed line (URL and quote) for that build, and the Chrome Stable release lines (URL and quote) showing both the 2026-11-11 and the 2026-11-17 Critical sets are in that build; or the "none" outcome with the newest release checked and its build.
4. **The owner's call** — only where the answer is "none": a request to the owner for the QC-40 dated exception, named as the owner's call, with the date it is due (2026-12-11, 30 days from the 2026-11-11 advisories). The note does not grant, take or record the exception. Where a release carries both, leave the section out.
5. **Read on** — the date the feeds were read, and each feed's URL.

Where the facts come from: Playwright's own feed says what each release installs (the Python package's release notes, and the `browsers.json` inside that release's wheel, which gives the build number — reading a wheel from the package index installs no browser). Chrome's own Stable release posts say what each Stable release fixes. The request's figures (`158.0.8127.18`, the two Critical-fix dates) are the starting point, measured and not copied; where a feed disagrees, the note states what the feed says. A higher version number is not evidence on its own: a build carries a Critical set when a Chrome release line names that build, or an earlier build on the same branch, as the release that fixes the set. Where no line shows a build carries a set, the note says the vendor does not say and treats the build as not carrying that set. Anything run to measure — for example installing a browser to read `--version` — runs in a disposable copy made with `mktemp -d` and removed from outside it, with Playwright's browser folder pointed at the scratch through `PLAYWRIGHT_BROWSERS_PATH`, so the machine's shared Playwright cache, the four end-to-end browsers and the product's main checkout stay as they were. The note names no home folder, no login name and no repository `<owner>/<name>` address; a vendor URL may be quoted.

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- `system/projects/tracker18/docs/<YYYY-MM-DD>_behave-browser-build.md` exists, sits directly in that folder, and its date equals the day the feeds were read — the same date the note's *Read on* section gives. Check: the filename's date and the note's stated read date agree.
- The note's first section states the target release and its four-part Chromium build, or "no Playwright release carries both" with the newest release checked and its build — check: reading the note's first lines, nothing else needed to find the next station's target.
- The note states the full four-part Chromium version `playwright==1.65.1` installs, with the vendor-feed URL and the quoted line — check: the version has four dot-separated parts and the quoted line is present beside the URL.
- For a named target release: the note gives the build, the Playwright feed line (URL and quote), and Chrome Stable release lines (URL and quote) for both the 2026-11-11 and the 2026-11-17 sets — check: both sets are cited by a line that names this build or an earlier build on the same branch, never by a version-number comparison alone. For the "none" outcome: the note names the newest release checked and its build.
- The owner's-call section is present if and only if the answer is "no Playwright release carries both", names the QC-40 dated exception as the owner's call with its due date, and records no grant, no taking and no exception — check: reading the section against the answer.
- The note names no machine: no home folder, no login name, no repository `<owner>/<name>` address — check: `git grep -nE '/Users/|/home/' -- system/projects/tracker18/docs/<YYYY-MM-DD>_behave-browser-build.md` returns nothing, run on the branch.
- The pin, the lock and the scenarios are byte-identical — check: `git diff --exit-code "$(git merge-base main HEAD)" -- products/tracker18/.behave/` exits 0, run on the branch.
- No product file changed — check: `git diff --exit-code "$(git merge-base main HEAD)" -- products/tracker18/` exits 0.
- One note, and nothing else, outside the change's own folder — check: `git diff --name-status "$(git merge-base main HEAD)" -- . ':!system/projects/tracker18/journey/tobiishi/2026-11-19_behave-browser-build-note/'` lists exactly one line, an `A` for the note.
- The product's main checkout is left as it was — check: `git status --porcelain` on the main checkout reads the same before and after any measurement the run made.

#### Held by review

- The note's facts are read from the vendors' feeds, not memory — covered by no test and no command. The observable is the quoted line and URL beside every figure, and a reader reopens them. The reading is held by the diff.

#### Implement

Verified by review — no test.

#### Verification gate

Run the full suite from the change worktree's root: `uv run --locked --project products/tracker18 pytest products/tracker18/tests/` (the card's `Test command:`; measured on the tree this change produces at `3473 passed, 2 skipped`), and run each review command above on the branch.

Pass criteria: every criterion above is met on reading the diff; the suite has no new failures against `3473 passed, 2 skipped`.
