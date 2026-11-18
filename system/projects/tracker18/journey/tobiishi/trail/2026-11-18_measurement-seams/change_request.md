# Change request — 2026-11-18_measurement-seams

---

**Request:** Make the timed-run harness take its measurements handed in. Today `main` in `products/tracker18/tests/timed_run.py` calls module-level measurement functions (the task filter, the task sort, the project summary and the others), and four tests in `products/tracker18/tests/integration/test_timed_run.py` reject a measurement by swapping one out with `monkeypatch.setattr(harness, …)`. Give `main` a parameter for each measurement it takes, defaulting to the real one so running `python3 tests/timed_run.py` is unchanged, and rewrite those four tests to pass a hand-written fake for the parameter instead. When it is done, `grep -nE "monkeypatch.setattr\(harness" tests/integration/test_timed_run.py` run from the product root prints nothing, the tests still reject the same measurements they reject today, `python3 tests/timed_run.py` exits 0, and `uv run --locked pytest tests/` exits 0. The one-second limit and what the timed run measures must not change, tracker17's copy of the same tests must stay untouched, and the two timing tests that fail under heavy load are not touched here (the next station owns them). If one of them fails with the load average above 12, a repeat at lower load decides it.

**Sizing:** one capability, one merge: the harness's entry taking its measurements as collaborators, with the four tests that depended on the old swap. The change and its proof stay together; the timing fix is a separate capability and waits for the next station.

**Category:** nfdr
**Behaviour:** changing
**Classified because:** the station reshapes the harness's test tooling, which is `nfdr` work, and `main` gains parameters, so what a public name accepts changes, which makes it `changing`.

---

**Sealed:** 2026-11-19 — accepted; merged to `main` via `--no-ff`.
Environment: owners-mac — no CI
