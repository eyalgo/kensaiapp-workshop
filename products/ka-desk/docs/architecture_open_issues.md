# Architecture open issues — ka-desk

> Companion to `adr/` and `nfdr.md`. The Principal Architect authored both records
> non-interactively; this file holds what the run could not settle from its inputs — the FDR, the
> PRD, the project's finish line and the documents the project card's `Source material:` line names,
> and the SRS and the SDD where the product has them. Where the product has an SDD, every decision
> none of those inputs states is a choice to confirm here.
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this file**, then
> re-run `product-architecture`. It folds your answers into the records and drops the resolved items.
> When nothing is left open, `product-architecture` **deletes this file**: no file = the records are
> done.
>
> Your answers are never thrown away. Each time the Principal Architect folds them in, it first copies
> this file whole to `docs/trail/architecture/` — so what you decided, and why, stays readable and
> citable for good.
>
> **§ 3 is raised, not asked.** These records bind every later change, so the seats that live under
> them find gaps the authoring run could not. § 3 is where such a seat says so, against both records
> — an ADR's binding and an NFDR obligation reach the same file.

---

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override

None.

## 3. Raised from downstream — an item from a seat that did not write these records

### 3.1 The adapter list, the `std::fs` exceptions and the entry points leave out macOS's reduced-motion setting
- **Raised by:** PM — 2026-12-10
- **Which record:** `nfdr.md` QC-12 and its § 10 row, QC-20 and QC-25; and `threats.md`, its `## Trust boundaries` line for the test build
- **Tracked by:** `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`
- **What it blocks:** Nothing is blocked today. The records state a set the product no longer matches, so the layer-6 check and the security review read an out-of-date set.
- **Where it shows:** `ka-desk-app` now reads macOS's reduced-motion setting through a `reduced_motion` adapter (`products/ka-desk/crates/ka-desk-app/src/adapters/reduced_motion.rs` lines 13–23), and the test build's scripted setting reads a file behind `#[cfg(feature = "test-bridge")]` (`products/ka-desk/crates/ka-desk-app/src/adapters/reduced_motion.rs` lines 3 and 10; `reduced_motion/scripted.rs` line 2 calls itself "One of the three places besides the three owners that name `std::fs`"). `src/main.rs` reads a fourth test variable, `KA_DESK_TEST_REDUCED_MOTION` (`products/ka-desk/crates/ka-desk-app/src/main.rs` line 187). QC-12 (`nfdr.md` lines 169–187) lists the adapters without `reduced_motion` and names two test-build `std::fs` exceptions; its § 10 row (line 676) says two. QC-20 (lines 271–274) names two test-build files that name `std::fs`. QC-25 (lines 313–321) lists the entry points without the reduced-motion setting and names "the three `KA_DESK_TEST_*` variables". `threats.md` line 16 names "the three `KA_DESK_TEST_*` variables", and no line names macOS's setting as something that crosses into ka-desk.
- **If a document has to be written:** None. The records are revised by `product-architecture`; `threats.md` was written by the same run (`nfdr.md` RN-32).
- **Answer:** <the owner fills this in>

**How it closes.** `product-architecture` folds it on its next run like any other item here.

### 3.2 § 9 does not name the release reader of macOS's reduced-motion setting among what no automated layer reaches
- **Raised by:** PM — 2026-12-10
- **Which record:** `nfdr.md` § 9, the paragraph on what no automated layer reaches
- **Tracked by:** `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`
- **What it blocks:** Nothing is blocked. The owner's release check that motion works is the only check that reaches the reader, and § 9 does not say so.
- **Where it shows:** The release reader asks `NSWorkspace` directly (`products/ka-desk/crates/ka-desk-app/src/adapters/reduced_motion.rs` lines 13–23); every automated test uses the scripted reader, which exists only in the test build. `nfdr.md` lines 623–632 name the bridge's Tauri adapter, the command handlers, the window and the installer as reached by no automated layer, and not this reader.
- **If a document has to be written:** None.
- **Answer:** <the owner fills this in>

**How it closes.** `product-architecture` folds it on its next run like any other item here.
