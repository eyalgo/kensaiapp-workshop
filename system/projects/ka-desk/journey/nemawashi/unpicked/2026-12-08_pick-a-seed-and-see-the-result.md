# 根回し Nemawashi seed — ask for a seed pick and see the result

## What it is

This seed delivers the first complete workflow: add one instance, select its project, ask the PM to pick, and see the picked seed after the server reads it (`products/ka-desk/docs/SDD.md:L320-L329`). The PM is the project manager role that picks a seed; a seed is an idea waiting to be worked (`products/ka-desk/docs/SRS.md:L25-L32`).

Serves the Way `show-it-real`: the window distinguishes asking for work from observing its result, making the real journey visible (`system/michi.md:L11-L18`; `products/ka-desk/docs/SDD.md:L324-L325`). It also serves `design-to-the-edge` through the reference-based scene, usable controls and stoppable motion required on this first workflow (`system/michi.md:L20-L24`; `products/ka-desk/docs/SDD.md:L207-L217`). This moves toward the finish line's live, truthful and role-owned action bars (`system/projects/ka-desk/finish_line.md:L12-L21`; `products/ka-desk/docs/SDD.md:L327-L327`).

Rests on the software design document (SDD), §§ 2–4, with no earlier workflow required (`products/ka-desk/docs/SDD.md:L325-L325`). Implement its native adapters, pure Rust policy, typed surface boundary and accessible rendering together; apply the functional and quality contracts throughout (`products/ka-desk/docs/SDD.md:L100-L217`; `products/ka-desk/docs/nfdr.md:L35-L177`).

**Entry gate:** do not begin implementation until real server contracts establish instance validation, project enumeration, current readings, a role-attributed pick offer, admission and request/run reconciliation (`products/ka-desk/docs/SDD.md:L318-L325`). A listed tool alone does not establish eligibility, and fixtures prove only ka-desk's side; require the withheld-reply/restart conformance check (`products/ka-desk/docs/SDD.md:L164-L178,L515-L520`). Missing server capabilities remain the server owner's work, outside this seed (`products/ka-desk/docs/fdr.md:L275-L275`; `products/ka-desk/docs/PRD.md:L552-L577`).

## Source

Cut from `products/ka-desk/docs/SDD.md` § 6 S-1, slug `pick-and-see`: “ask the PM to pick when the server offers it, and see the resulting picked seed” (`products/ka-desk/docs/SDD.md:L320-L329`). Carry its complete reached-when and §§ 2–4. Its traces cover the product requirements document (PRD), software requirements specification (SRS) and user experience design (UXD), narrowed to first use, the seed-pick request, its observed result and recovery (`products/ka-desk/docs/SDD.md:L324-L328`).

The functional design requirements (FDR) bind first use, core discovery, settings recovery, truthful requests, live recovery and motion (`products/ka-desk/docs/fdr.md:L56-L116,L161-L236`). The non-functional design requirements (NFDR) bind their enforcement, including safe requests, narrow privileges, settings integrity and isolated tests (`products/ka-desk/docs/nfdr.md:L35-L560`).

Measured 2026-12-08 at `429792e20a1aa1b7c255b7bbd07bc424870294c1`: the core exports only its error module, the native entry returns, and the web entry logs startup (`products/ka-desk/crates/ka-desk-core/src/lib.rs:L1-L4`; `products/ka-desk/crates/ka-desk-app/src/main.rs:L1-L5`; `products/ka-desk/web/src/main.ts:L11-L18`). The workflow therefore needs implementation beyond that skeleton; `ls products/ka-desk/crates/ka-desk-app/src products/ka-desk/web/tests/e2e` showed only `main.rs` and an empty browser-test listing on that date.

## Stations — dynamic checklist

Proposed route; the PM re-cuts it when picked (`<CORE>/templates/journey-templates/nemawashi_template.md`, opening SECTIONS contract).

- [ ] `enter-and-pick` — through a native folder chooser, find or choose the instance's core, validate the instance through the server and select a server-listed project. Show current context and the eligible pick, name its role and acknowledgment, then show the picked seed only from a later valid reading (`products/ka-desk/docs/SDD.md:L324-L325`).
- [ ] `recover-without-repeating` — withheld replies, double presses, timeout, disconnect and quit/reopen admit no duplicate and claim no unobserved result. Preserve unknown acceptance, server refusals, old readings and responsive controls; recover missing tools, missing core and damaged settings without losing or expanding permitted persistence (`products/ka-desk/docs/SDD.md:L164-L178,L184-L205,L324-L324`).
- [ ] `prove-the-first-workflow` — keyboard use, focus, contrast, pause, live reduced motion and offline fonts meet the inherited surface contract. The native entry, web entry, scripted reconciliation fixtures and `web/tests/e2e/pick-and-see.spec.ts` exist; each named test collects and passes (`products/ka-desk/docs/SDD.md:L207-L217,L316-L324`). Run from `products/ka-desk`: `cargo test -p ka-desk-core`, `cargo test -p ka-desk-app`, `cargo test -p ka-desk-app --test architecture`, and `pnpm --dir web exec playwright test tests/e2e/pick-and-see.spec.ts` (`products/ka-desk/docs/SDD.md:L324-L324`). Meet applicable NFDR checks and Behave behavior scenarios through the real-core test bridge; automated checks use isolated fixtures (`products/ka-desk/docs/SDD.md:L316-L324`; `products/ka-desk/docs/nfdr.md:L514-L560`). A real Mac window completes pick, observation and recovery against a prepared project; real-server conformance proves duplicate exclusion across restart (`products/ka-desk/docs/SDD.md:L324-L324`).

## Relation to existing work

`ka-desk · nemawashi · 2026-11-25_install-ka-desk-from-a-disk-image` installs and checks the useful workflow delivered here; it is the owner's second delivery (`products/ka-desk/docs/SDD.md:L331-L340,L399-L409`). This seed creates neither another installation candidate nor an installation prerequisite for the five later expansions (`products/ka-desk/docs/SDD.md:L399-L409`).

## Out (later / elsewhere)

Launcher control, stopped-question answers, the remaining role moves and owner choices, complete list search, multiple-instance management and installation are the later workflows (`products/ka-desk/docs/SDD.md:L328-L328,L331-L395`). First-use handling, settings integrity, failure recovery and safe requests remain inside this seed (`products/ka-desk/docs/SDD.md:L328-L328`). No direct journey reads or writes, local eligibility rules, durable request ledger, document editor or server implementation (`products/ka-desk/docs/SDD.md:L164-L178,L489-L495`).
