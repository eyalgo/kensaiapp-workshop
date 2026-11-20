# Self-answer report — `adr/` and `nfdr.md`

## Header

- **Companion:** `products/tracker18/docs/architecture_open_issues.md`
- **Document:** `products/tracker18/docs/adr/` (ADR-0008, Proposed) and `products/tracker18/docs/nfdr.md`, version 17
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-20
- **Sources re-read:** None. This run gave no answer, so no answer rests on an outside source.

## Items worked

None this run.

## Left for the owner

None this run.

## Skipped

### 1.2 — How does the end-to-end layer reach the container runtime under the house testing rule and the gate's empty home?

- **Bucket:** 1. Open issues — questions with no answer yet
- **Why skipped:** The owner has already answered it. Its **Answer** slot reads "(b). The owner,
  2026-11-20", and that answer landed in commit `295a3983`, after the last round
  (`products/tracker18/docs/trail/architecture/self_answer-24.md`) left the item for the owner. A
  filled slot is an answer already given, so it stays exactly as written. The answer matches what the
  last round said it would have given: the harness reaches the runtime only through the socket that
  `DOCKER_HOST` names, or else `/var/run/docker.sock`, the empty home does not change, and shared
  core's end-to-end exception gets wider.

  The fold has not run on it yet. ADR-0008 still says the point waits on the owner and that the record
  stays Proposed until the point is answered. NFDR version 17 still says the companion keeps § 1.2. So
  `product-architecture` has a real answer to fold.

  Filled slots skipped: 1. Open slots left for another seat: 0. Sections 2 and 3 hold no items.

  **Not raised on the records.** I read ADR-0008 whole and NFDR § 9's layer-5 statements. Nothing in
  them is false beyond what the fold of § 1.2 will change, so this run raises nothing on them. One
  note for the fold: the owner's answer also needs shared core's testing rule to change. The
  answer's own option text says that change is "raised there". That rule is core doctrine, not a
  product document, and no companion template names it, so this run opens no companion for it. The
  last round warned that the wording should say "a socket the test names outside the home", because
  on this Mac `/var/run/docker.sock` links to a socket under the home folder
  (`products/tracker18/docs/trail/architecture/self_answer-24.md` § 1.2, point 5). The fold should
  carry that warning to wherever the core change is raised.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
