# Security report

Security: reported

**Change:** `tracker18 · tobiishi · 2026-11-18_carry-tracker17-code`, tracker17's tracker carried into
tracker18 and run on 8018.
**Reviewed by:** the Senior Engineer, `development-security`, 2026-11-18, on the change's branch at
the green code-integrity commit (`bbe6c7e`).

## Why the run stopped
none

## Left for the PM
- The dependency audit did not run: the NFDR names no dependency audit. tracker18's `docs/nfdr.md`
  carries tracker17's constraint set (ADR-0001), whose § 9 says "no audit command exists for this
  product: the Python packet names none", and tracker18's own QC-40 (§ 2) ends "No command can
  measure a window"; § 10 holds no audit row. `osv-scanner` ran in its place on this run only and
  found nothing, but it is not the audit the NFDR owes. Detailed under `## Dependency audit`.

## Dependency audit
skipped — the NFDR names no dependency audit. Read from `products/tracker18/docs/nfdr.md` § 2 QC-39
and QC-40 (the pins and lock rules, verified by the layer-6 pins test and `uv lock --check`, neither
of which reads advisories), § 10 (no row names an audit or an advisory feed), and tracker17's
`docs/nfdr.md` § 9 line 521, carried by reference through tracker18's ADR-0001. No command was
invented in its place. No exception record exists for the product (`checks/deps/` is absent), none
was needed, and the instance holds no `system/upkeep.md`; none was created because no exception was
written.

## Scanners
- osv-scanner: 2.7.0 — found nothing
- Semgrep CE: 1.182.0 — found nothing
- gitleaks: 8.30.1 — found nothing

How each ran. `osv-scanner scan source --format json` with one `--lockfile` for each of the two files
that resolve the product's own dependencies, `products/tracker18/uv.lock` (13 packages: the `dev`
group, mypy 2.4.0, pytest 9.1.1, ruff 0.16.10, and what they pull in) and
`products/tracker18/.behave/uv.lock` (16 packages: behave 1.3.3, httpx 0.28.1, playwright 1.65.1,
and what they pull in). Exit 0, empty results; `normalise --from osv-scanner` read it and returned an
empty list. Semgrep CE ran `scan --config p/default --metrics=off --json` over `products/tracker18`
and the nine files the diff touches under the change's journey folder: exit 0, 0 results, 0 errors.
gitleaks ran `dir --redact --no-banner` once over `products/tracker18` (about 16 MB scanned) and once
over each of those nine journey files: ten runs, each exit 0, "no leaks found", 0 findings in every
report.

## Advisories
| Advisory | Dependency | Reported by | Answer | What was done | Commit |
|---|---|---|---|---|---|
| none | — | — | — | neither the audit (which the NFDR does not name) nor osv-scanner reported one | — |

## Exceptions and upkeep rows
none

## Holes in the code
none.

The threat lists applied. The product is code that serves, stores and processes input — a loopback
HTTP server over a JSON file — so the OWASP Top 10:2025 list was applied, with Anthropic's five
categories as its corners. It holds no skill, prompt or launcher: `.behave/` is test code, so the
agentic list (ASI01–ASI10) does not apply to it. The NFDR's boundaries B-1 (the listener), B-2 (the
saved data at start), B-3 (typed text shown back) and B-4 (setup) were the places looked at.

What was traced, per phase. *Context:* the carried code's own patterns — one escape point
(`web/pages.py` `_escape`, SEC-4), one address builder (`web/routes.py` `_address`, RT-8, through
`urlencode`), the pre-routing check `_refused_before_routing` (Host must equal the bound
`host:port`; `Sec-Fetch-Site` of `cross-site` or `same-site` is refused), and a submission answered
only when `Sec-Fetch-Site` is `same-origin`. *Comparison:* the diff is the whole product, carried
from tracker17 with only the port (`main.py` `ADDRESS`) and the name constants changed (CP-2); no
new entry point, header, file read or tool grant was added relative to tracker17. *Assessment:*

- A01/A07 (access control, authentication): not applicable by NFDR § 3 — one operator on loopback,
  `127.0.0.1:8018`, no login. The Host check closes DNS-rebinding and the `Sec-Fetch-Site` check
  closes cross-site form posts (CSRF) for every submission route.
- A05 (injection): every operator-typed value that reaches a page goes through `_escape` — checked
  at the task row (title, assignee, labels), project headings and names, the delete and cancel
  confirmation sentences (`confirm_strip` escapes its sentence once, L814), the project-delete
  failure line (L978), label and comment outcome lines, assignee refusals, hidden form values and
  option values. Path parameters are `[0-9]+` by route pattern and read with `int`; a value too long
  for `int` is "an identity nothing holds". The only file read on a request is the fixed
  `web/style.css` beside the module; the `/surface/` file route of QC-75 is not in this change. No
  query is built, no shell runs, no template engine is used.
- A04 (cryptographic failures): no key, token, password or random value exists in the product.
- A08 (integrity, code from data): saved data is read with `json.loads` only, then shape-checked
  key by key (`persistence/saved_data.py` `_unpack`, `_decode_task`, `_decode_comment`) before
  the domain's own rules run; a lone surrogate is refused; no `pickle`, `eval`, YAML or dynamic
  import.
- A02/A09 (misconfiguration, logging): the handler writes no request line (`log_message` is empty,
  OB-1), `send_error` answers with the status and an empty body, so no library text or stack
  reaches a response; failures go to standard error as the action and the error type (OB-3). Every
  response carries `Content-Security-Policy: default-src 'self'; script-src 'none'; form-action
  'self'; frame-ancestors 'none'` and `Connection: close`.
- A06/A10 (insecure design, exceptional conditions): a non-numeric `Content-Length` is a 400; a
  non-UTF-8 form body is a 400; an unreadable saved file is served as one plain page and never
  written to (`listen_unreadable`); the saved-data claim is an `flock` on the directory and a
  failed claim for any reason but contention changes nothing. No check fails open.
- A03 (supply chain): Half 1's, above.

Candidates read a second time and dropped below the floor: a `Content-Length` with no upper bound
(resource exhaustion — excluded); the `script-src 'none'` policy differing from the restated
QC-34's `'self'` (stricter than the obligation, and the script is a later station's — not a hole);
`tests/conftest.py` resolving command-line paths (test code — excluded). Semgrep and gitleaks
supplied no candidates.

## Not checked
none. Every scanner ran, every file the diff touches was read, and the suite was not run by this
step because no dependency fix and no hole fix was made that would need proving.
