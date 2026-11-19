# 宿場 Shukuba — the owner's answer on the `.behave/` browser build is recorded in the NFDR

*Item 2 on the active 根回し Nemawashi `tracker18 · nemawashi · 2026-11-19_move-the-behave-browser-pin`. Slug: `owner-call`.*

## What it is

The owner's own leg. The dated note from `measure-now` found no Playwright release whose Chromium carries
both Critical sets, so the next move under QC-40 is the owner's: a dated exception, replacing or removing
the browser-driving library, or leaving the pin to move once a release carries both. The answer reaches
`products/tracker18/docs/nfdr.md` through its companion's item, folded by `product-architecture`. No agent
answers it in the owner's place.

## Reached when

- `grep -nE '^- \*\*RN-(19|[2-9][0-9]):\*\*' products/tracker18/docs/nfdr.md` finds a Review Note that
  records the owner's dated answer on the `.behave/` browser build under QC-40 — one of the three paths,
  with its date and, for an exception, its reason and its end. RN-19 alone does not meet this: it records
  only the return to Draft while the item waited.
- The answer came through the companion's item: the cycle file the fold wrote under
  `products/tracker18/docs/trail/architecture/` carries the owner's answer to that item, and the Review
  Note cites it.
- Where the answer is the exception, the seed's `move-the-pin` is recorded as not walked; it is not
  opened as a station.

## Guardrail

- **Not here:** moving the pin — `move-the-pin`, item 3 of `tracker18 · nemawashi · 2026-11-19_move-the-behave-browser-pin`, walked only where this answer leaves the pin to move.
- No agent writes the owner's answer, and this station edits neither `nfdr.md` nor its companion: the fold is `product-architecture`'s.
- `.behave/pyproject.toml` and `.behave/uv.lock` stay as they are under this station.
