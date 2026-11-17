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
>
> **An item may name the seat that answers it.** Any item in any section carries an optional
> `- **Seat:** <seat>` field beside its other fields. Its value is the name of the agent whose posture
> answers the item — `cto`, `cpo` or `cdo`. An item with no usable value, whether the field is absent,
> empty or still the `<seat>` placeholder, is answered in the seat of the skill that produced this file.
> The field names the *answering* seat. It is not the seat that raised the item (`Raised by:` /
> `Held by:`), and it is not the document an answer belongs to.
>
> **An item in §§ 1–3 names the seat that raised it.** An item the CPO raised is a product call and
> an item the CTO raised is a technical one, and the answer that settles one does not settle the
> other. **§ 4 names two seats and no raiser** — a
> disagreement is not something one seat asked, it is two positions held by different seats, and the
> answer that settles it picks between them.
>
> **§ 5 names a raiser from outside the SDD's lanes entirely.** §§ 1–4 are all the SDD's own three
> lane seats; § 5 is a seat that never held a lane in it, reading it long after it settled and
> finding something only the SDD can fix. Its `Raised by:` therefore takes a wider set than §§ 1–3's,
> which stay fixed to the three lane seats on purpose.

> **No producing run wrote this file.** A `companion-self-answer` run opened it on 2026-11-17, in the
> owner's seat, while answering `products/tracker18/docs/fdr_open_issues.md` § 2.3, to carry item 2.1
> below. `product-sdd` has no record of writing it. The file exists because that answer confirms an
> FDR that names no list of Linux systems for the end-to-end tests. The FDR names none because the
> SDD gives none: one sentence the SDD carries from tracker17 points at a list that tracker18's SDD
> no longer holds. The document that has to change is the SDD. The item sits in § 2 with `Raised by:`
> naming that run, which is not one of the three lane seats, because the run that raises an item puts
> it in choices to confirm. The reasoning is in `products/tracker18/docs/trail/fdr/self_answer-1.md`
> § 2.3.

---

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — a best-effort answer was drafted; confirm or override

### 2.1 Say where on Linux the end-to-end suite runs, now that it drives the machine's own browsers
- **Raised by:** the `companion-self-answer` run on the FDR's companion, in the owner's seat (not one of the three lane seats; see the note above)
- **Seat:** cto
- **Drafted into the SDD:** nothing yet. This item asks the CTO to restate RT-3 so that it no
  longer points at a list RT-4 does not hold. It also asks the CTO to state, in RT-4 or RT-3, where on
  Linux the end-to-end suite runs under tracker18's design. If the CTO finds a narrower set of Linux
  systems than the tracker's, the SDD names it and says where it comes from. If the CTO finds the
  suite runs wherever the tracker runs and the browsers install, the SDD says that, and the
  "fewer Linux systems" sentence goes.
- **Rationale:** SDD § 4 carries tracker17's RT-3 unchanged. That condition says "The end-to-end
  suite runs on fewer Linux systems than the tracker, and RT-4 says which". tracker17's RT-4 named
  those systems as the ones its pinned browser-driving library, Playwright, lists: Debian 12 and 13,
  and Ubuntu 22.04, 24.04 and 26.04. tracker18 restates RT-4. It drops Playwright for Selenium and
  the machine's installed Chrome, Edge, Firefox and Safari, and names no Linux system. The
  restatement opens "As tracker17's RT-4, with the browser-driving library changed", so a reader
  cannot tell whether tracker17's Playwright list still stands. It cannot stand: that list belongs to
  a library tracker18 no longer uses. So RT-3's carried sentence now points at nothing, and the FDR
  has no source for a rule like tracker17's R-120. The FDR's PD-8 therefore states only what the SRS
  and SDD do say: the Safari leg runs only on a Mac (SRS NFR-11). Its R-120 is not carried
  (`products/tracker18/docs/fdr.md` RN-3, RN-4). Which Linux systems the four browsers and their
  drivers support is a measurement for the runtime lane, which is the CTO's (SDD § 4, "The runtime
  and how it is started — CTO"). This item does not guess at it.
- **If overridden:** if the CTO keeps RT-3's sentence as it is, it still points at nothing, and the
  FDR stays with no Linux list. If the CTO names a list, the FDR gains a rule naming it in the setup
  instructions, the way tracker17's R-120 did, and PD-8 says the end-to-end tests run only there.
  That change goes through a `product-fdr` run after this SDD is folded. If the suite runs wherever
  the tracker runs, the FDR needs no change.
- **Confirm or override:** override: nothing was drafted, so this is the decision. Restate RT-3 under its own ID and keep its sentence that the end-to-end suite runs on fewer Linux systems than the tracker, with RT-4 as the source. The bound is no longer a pinned library's list. It is where the browser vendors publish Chrome, Edge and Firefox for Linux, and it moves on the vendors' schedule, not on a pin in tracker18. RT-4 states that rule and the set as read on 2026-11-17: 64-bit x86 Linux on Ubuntu 18.04 or later, Debian 10 or later, openSUSE 15.5 or later, or Fedora Linux 39 or later. That is the list Chrome's and Edge's own requirement pages both give. Firefox names libraries, not systems, and each system on the list meets them. Selenium's driver manager runs on Linux x64 and arm64, but Microsoft publishes no Edge for Linux arm64, so on arm64 Linux the Edge leg fails for a missing browser and the suite does not run. The instructions carry the rule, the list with its date, and the three vendors' pages. They say the browsers install through the system's package manager, which asks for administrator rights, and that the tracker and `uv run pytest tests/` need none of that. The restated RT-3 points at a risk in this document's § 11, which the fold adds: Linux is named as supported and the suite has not passed there, on the model of tracker17's § 11 R-9. Today the carried RT-3's "(§ 11 R-9)" resolves here to the design-tokens risk. § 6 S-1's artifact line then cites this document's RT-3, not tracker17's. The FDR's side is raised on `products/tracker18/docs/fdr_open_issues.md` § 2.4, committed as `9b76055`. Reasoning: `products/tracker18/docs/trail/sdd/self_answer-2.md` § 2.1.

## 3. Cut calls to confirm — where the slicing could reasonably have gone another way

None.

---

## 4. Disagreements — two seats hold different positions and neither yields

None.

## 5. Raised from downstream — an item from a seat that did not write the SDD

None.
