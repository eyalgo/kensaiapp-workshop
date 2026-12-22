# Finding — the skeleton cannot update the code-quality support it placed itself

Found by an owner's session walking ka-desk on 2026-12-10, after the change
`2026-12-09_keep-the-project-view-truthful` sealed and the build-idea queue ran its first row, the
companion sweep.

## What happened

The sweep's card half finished. Its skeleton half then stopped, and the walk ended `machinery`:

> product-skeleton: Code-quality support generation did not complete. Diagnostic: Cannot install
> code-quality support: existing product-owned content conflicts at docs/code-quality.md,
> tools/code_quality.pyz. Resolve the conflicts before generating support again.

Nobody had edited either file. Both were placed by the skeleton the same morning (commit `26df16d4`,
2026-12-09 06:14), and `git log` names no other commit on either path. Between that run and this one
KensaiApp's code-quality update landed (`core/tools/CHANGELOG.md`, the `size_budget` entries), which
changed what the skeleton writes for those two files.

## The defect

`core/tools/kensai/domain/quality_support.py` (`QualitySupport.plan`):

- lines 22–23 render the files it would write today and read what is on disk;
- line 30 calls any existing file whose bytes differ a conflict;
- line 35 writes only when no support file is present at all.

The skeleton keeps no record of what it placed. It cannot tell its own earlier output from content the
product changed, so any change to what it writes makes every product that already took code-quality
support halt on its next card run. There is no upgrade path short of deleting the files by hand.

What would close it: record what was placed (a digest per file), update a file that still matches its
record, and refuse only a file that no longer does.

## A second defect, met on the way

`tools/code_quality.pyz` was never committed. The workshop's `.gitignore:3`, the stock Python line
`*.py[codz]` meant for byte-compiled files, also matches `.pyz`. The product's own
`docs/code-quality.md:63` and `.github/workflows/code-quality.yml:45` run that file, so a fresh clone,
or CI, does not have it. The skeleton places a file that a standard Python `.gitignore` drops, and it
does not say so.

## Recovery taken here

On the owner's word. Removing only the two conflicting files did not work: the card launcher's skeleton
half then refused "an incomplete support set" (`quality_support.py:25-29`), because the skeleton
installs its five support files all or none. All five were removed (`code-quality.json`,
`code-quality-tools.json`, `.github/workflows/code-quality.yml`, `docs/code-quality.md`,
`tools/code_quality.pyz`), and `product-skeleton/launcher.sh ka-desk` placed the set again: the first
three came back byte-identical, and the guide and program were committed new (`3275dbdc`). `.gitignore`
now lets a product's `tools/*.pyz` in, so the program is committed for the first time.
