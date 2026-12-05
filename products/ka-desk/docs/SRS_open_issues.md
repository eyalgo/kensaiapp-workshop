# SRS open issues — ka-desk

> Companion to `SRS.md`. The CTO authored the SRS non-interactively; this file holds
> what it could not settle from the inputs (the PRD and any context/constraints).
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this
> file**, then re-run `product-srs`. It folds your answers into the SRS and drops the
> resolved items. When nothing is left open, `product-srs` **deletes this file**: no file =
> the SRS is done.
>
> Your answers are never thrown away. Each time the CTO folds them in, it first copies this
> file whole to `docs/trail/srs/` — so what you decided, and why, stays readable and citable
> for good.
>
> **§§ 1–2 are the CTO's own questions; § 3 is somebody else's.** A seat reading the SRS long after
> it settled can find a gap the authoring run had no way to see, and § 3 is where it says so.

> Opened by the Chief Design Officer's companion-self-answer run on `products/ka-desk/docs/UXD_open_issues.md`, while checking item 2.1, on 2026-12-05.
> No product-srs run wrote this companion. It asks the Chief Technology Officer to remove a warning contradicted by the current experience document.
> The reasoning is recorded in `products/ka-desk/docs/trail/uxd/self_answer-6.md`.

---

## 1. Open issues — technical questions with no answer yet

None.

## 2. Choices to confirm — the CTO drafted a best-effort answer; confirm or override

### 2.1 Remove the resolved warning about experience alignment with PRD version 7

- **Seat:** cto
- **Drafted into the SRS:** Proposed correction: remove the final Open Questions entry about missing step-role gating and an empty waiting part leading a resting project. Keep the separate question about a run dying before the server reports it. This proposal is for the next product-srs fold, not an edit made by this run.
- **Rationale:** The final warning claims those experience rules are absent (`products/ka-desk/docs/SRS.md:L346`). The current experience document gates running roles on server data and leads a resting project with its next move (`products/ka-desk/docs/UXD.md:L359-L361,L375,L394`). The warning therefore directs the design seat to repeat work already expressed in the document. The requirements themselves retain those same rules (`products/ka-desk/docs/SRS.md:L120-L124,L176`). Measured 2026-12-05.
- **If overridden:** Identify a remaining mismatch in the current experience document and narrow the warning to it. Do not retain the disproved claims or change the requirements to match the old warning. The separate run-discovery question remains independent (`products/ka-desk/docs/SRS.md:L344`).
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

## 3. Raised from downstream — an item from a seat that did not write the SRS

None.
