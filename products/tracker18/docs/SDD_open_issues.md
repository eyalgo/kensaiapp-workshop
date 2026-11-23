# SDD open issues — tracker18

> Companion to `SDD.md`. The CTO wrote the SDD; this file holds what that run could not settle from
> its inputs (the PRD, the SRS, the UXD, and any context or constraints), and the calls that are the
> CPO's or the CDO's to make. An item whose call is the CPO's or the CDO's carries that seat's
> `Seat:`; an item whose call is the CTO's carries `cto` or no `Seat:` field.
>
> **Answer inline** — fill each **Answer** / **Confirm or override** / **Keep or re-cut** /
> **Your call** slot — **commit this file**, then re-run `product-sdd`. It folds your answers into
> the SDD and drops the resolved items. When nothing is left open, `product-sdd` **deletes this
> file**: no file = the SDD is done.
>
> Your answers are never thrown away. Each time `product-sdd` folds them in, it first copies this
> file whole to `docs/trail/sdd/` — so what you decided, and why, stays readable and citable for good.

> **No producing run wrote this file.** The PM opened it on its own judgment, in a `shukuba-refine`
> run of 2026-11-23, to carry item 5.1, because the SDD is settled and nothing else beside it would
> bring this to the CTO. The SDD was not edited.

---

## 5. Raised from downstream — an item from a seat that did not write the SDD

### 5.1 TS-1 says every end-to-end test runs once in each leg, and a test that opens no page runs once
- **Raised by:** PM — 2026-11-23
- **Seat:** cto
- **Tracked by:** `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
- **What it blocks:** nothing is unbuilt; TS-1 now says something the suite does not do.
- **Where it shows:** § 4 TS-1, lines 620 to 622: "`uv run pytest tests/e2e/` runs every test once
  in Chrome, once in Firefox and once in WebKit, on every machine the suite runs on". `tests/e2e/`
  now holds two tests that open no page and drive no browser, among them `test_start_command.py`'s
  test of the real start command, and each is collected once with no browser id: the collection
  lists 50 ids, 16 under `chrome`, 16 under `firefox`, 16 under `webkit` and 2 with none. The draft
  for the fold: "runs every test that opens a page once in Chrome, once in Firefox and once in
  WebKit, and a test that opens no page once". ADR-0009 § Decision states the same sentence and is
  raised on the architecture companion.
- **If a document has to be written:** none.
- **Answer:** <the owner fills this in>
