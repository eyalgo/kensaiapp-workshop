# ADR-0001: Carry tracker17's accepted decisions and its constraint set into tracker18 by reference, under pins

**Status:** Accepted
**Date:** 2026-11-17

## Context

tracker18 keeps tracker17's features, rules and design, and its upstream documents carry tracker17's
by reference under the same IDs rather than copying them. The SRS carries tracker17's SRS at version
8 (SRS § 3.1, RN-1). The SDD carries tracker17's parts, seams and conditions at version 23 (SDD § 3,
§ 4 "What is carried", RN-1). The FDR carries tracker17's FDR at version 8 (FDR § *What tracker18
carries*, RN-1). Each upstream document gives the same reason: a copy is a second statement of each
item, and it can drift from the one tracker17's code was built against.

The design those documents carry was recorded in tracker17's decision log and bound in tracker18's
constraint set: sixteen records, ten of them accepted, and sixty-four entries in
`products/tracker17/docs/nfdr.md` at version 33. Every carried condition in tracker18's SDD rests on
one of those records, and every carried entry checks one of those conditions. So tracker18's records
had to say what happens to them. No upstream document says it.

## Decision

tracker18's decision log and constraint set carry tracker17's by reference, and write out in full
only what tracker18 changes or adds.

**The records.** tracker17's accepted records bind tracker18, reading "tracker17" as "tracker18", as
they stand in `products/tracker17/docs/adr/` at commit `da7d9b4`, of 2026-11-06, the last commit to
touch that directory before this record was written. Seven carry whole: tracker17's ADR-0004,
ADR-0007, ADR-0008, ADR-0009, ADR-0014, ADR-0015 and ADR-0016. Three carry with a part that a tracker18 record
stands in place of, and that part does not bind tracker18:

- tracker17's ADR-0001, the rule core behind server-rendered pages: its five parts and seven seams
  carry. tracker18's ADR-0002 adds the sixth part and the eighth seam, which tracker17's record says
  needs a new record.
- tracker17's ADR-0003, no script in any page: it does not bind tracker18. tracker18's ADR-0003
  stands in its place.
- tracker17's ADR-0013, the standard library alone and the suite's environment made with uv: it
  carries, except its sentence that the end-to-end layer drives Chromium. tracker18's ADR-0005
  stands in place of that sentence.

tracker17's six superseded records are not carried: a superseded record is not in force there
either. Nothing in tracker17's log is edited, because a tracker18 decision is not a tracker17 one.
A tracker18 record "stands in place of" a tracker17 record; it never supersedes one across the two
logs.

**The constraint set.** tracker18's `docs/nfdr.md` carries every entry of tracker17's NFDR at
version 33 that it does not restate. Restated entries keep their IDs, and new entries start at QC-65.
Its header states the carry rule.

**Names.** Inside tracker18's documents, tracker17's records are written "tracker17's ADR-n". An
`ADR-n` written alone names tracker18's own record. Inside a carried entry of the constraint set, a
`QC-n` names tracker18's entry of that ID, as the FDR's carry rule has its `R-n` IDs land in the FDR.
Every trace tag, review note, trail path, commit and measured result inside a carried entry or record
is tracker17's own, as the FDR's carry has its trace tags name tracker17's documents. So is a
browser or a library that a carried entry names as the one its end-to-end check drives: that name
records what tracker17's check ran on, and tracker18's end-to-end layer is ADR-0005's.

**The pin.** tracker17's log binds as it stands at `da7d9b4`, and its constraint set as it stands at
version 33. A later change to either reaches tracker18 only when one of tracker18's records or its
constraint set says so. tracker17 is finished, so the pin is expected to
hold.

## Alternatives ruled out

- **Re-record every carried decision in tracker18's log, and restate every entry.** It gives a cold
  reader one place to read. It lost because the copy is a second statement of ten decisions and
  sixty-four obligations, free to drift from the ones tracker17's code was built against. Every
  upstream document in tracker18's chain turned down the same copy for the same reason (SRS RN-1;
  SDD RN-1; FDR RN-1), and a constraint set that copied what the SDD carries would be the one
  document in the chain that did.
- **Start tracker18's log empty of tracker17's decisions, recording only what tracker18 adds.** It is
  the shortest log. It lost because the carried design would then rest on no record. A later change
  to the rule core, the saved data or the history rule could not find why it is shaped as it is,
  and the forbidden imports of tracker17's NFDR § 1.2 would bind nothing in tracker18.
- **Supersede tracker17's records where tracker18 departs from them.** It uses the log's own
  mechanism. It lost because it would edit the Status line of a finished product's record for a
  decision that product never made, and tracker17's own history would then say it runs a script.

## Consequences

Easier: tracker18's log holds only what is new, and a reader can set the two logs side by side and
see that only the surface changed, which PRD § Why This asks for. tracker18's code is tracker17's
code, copied (ADR-0007), so the carried entries check code that already passes them.

Harder: a cold reader of tracker18's records opens two logs and two constraint sets, and has to read
the names rule above to know which `ADR-n` is meant. A carried entry names tracker17's test modules,
commits and measurements. Its obligation and its check bind tracker18. Its evidence of being met is
tracker17's, and in tracker18 each carried entry is met only once the slice that copies its module
has landed.

Two carried records named a dependence on Chromium alone: tracker17's ADR-0007 (how a line break
counts against `maxlength`) and ADR-0015 (whether a page answered 202 with `no-store` is admitted to
the browser's history cache). In tracker18 the same dependence spans four browsers, because every
end-to-end test runs in each of them (SDD § 4 TS-1). The carried tests that check those two
decisions now run in Edge, Firefox and Safari too. A failure there is a discrepancy surfaced back to
this log, and it lands as a tracker18 record that stands in place of the carried one.

Undoing it costs a full restatement of the carried records and entries in tracker18's own files,
which is the copy ruled out above.

**Dependence:** tracker17's log and constraint set staying as they stand. They are this instance's
own files, and tracker17 is kept as a finished record (PRD § Assumptions).

## Traces to

- `products/tracker18/docs/SDD.md` § 4, "What is carried"; SDD Review Notes RN-1, RN-2 (the latter
  names tracker17's ADRs and NFDR as read by the SDD run).
- `products/tracker18/docs/SRS.md` § 3.1; § 7 C-5; SRS Review Notes RN-1.
- `products/tracker18/docs/fdr.md` § *What tracker18 carries from tracker17's FDR*; FDR Review Notes
  RN-1, RN-2.
- `products/tracker17/docs/adr/README.md` at commit `da7d9b4`, and `products/tracker17/docs/nfdr.md`
  at version 33.
- **Reconstructed, then confirmed.** No upstream document names tracker17's decision log or
  constraint set as carried. The carry is this record's reading of the chain's carry, applied to the
  two records the Principal Architect owns. The owner's seat confirmed it with two additions, the pin
  to `da7d9b4` and the sentence on a carried check's browser or library, both folded in above
  (`products/tracker18/docs/trail/architecture/cycle-1.md` § 2.1; the reasoning in
  `products/tracker18/docs/trail/architecture/self_answer-1.md` § 2.1).

## Binds

The carry rule in `nfdr.md`'s header, and every carried entry through it.
