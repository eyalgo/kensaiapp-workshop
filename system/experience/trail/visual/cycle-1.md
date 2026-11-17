# visual_restrictions open issues — kensaiapp-workshop

> Companion to `system/experience/visual_restrictions.md`. The CDO authored that document without stopping
> to interview you; this file holds the calls it made and wants your sign-off on — each with the
> reason behind it, and what moves underneath it if you override — plus the few things it genuinely
> could not settle.
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this file**, then
> re-run `experience-visual`. It folds your answers into the document and drops the resolved items.
> When nothing is left open, `experience-visual` **deletes this file**: no file = that document is
> done.
>
> **Commit before re-running.** The run that finishes a round removes this file, and git refuses to
> remove a file with uncommitted edits in it — so an uncommitted answer stops that run before it can
> commit anything, and the round's work is left on the floor.
>
> Your answers are never thrown away. Each time the CDO folds them in, it first copies this file
> whole to `system/experience/trail/visual/` — so what you decided, and why, stays readable and
> citable for good.

---

## 1. Open issues

### 1.1 Does every product here meet one accessibility standard, and which one?
- **Why it matters:** The fence has no accessibility entry, because nothing grounds one. A named
  standard would ground several limits at once. Proposed: WCAG 2.2 (Web Content Accessibility
  Guidelines) at Level AA. Under it, the fence would gain a contrast floor for text drawn over
  effects (1.4.3, 1.4.11). It would also gain a limit on flashing more than three times a second
  (2.3.1), and a pause control for motion that runs longer than five seconds (2.2.2). Without an
  answer, each product's own experience definition declares its own bar, and two products here may
  hold different ones.
- **What was searched:** `system/doctrine/` (no accessibility rule, checked 2026-11-17),
  `kensaiapp.md` § What this is about, and `system/michi.md`. Way 2 says a person can still see and
  use the product, but it names no standard.
- **Answer:** Yes. Every product here meets WCAG 2.2 at Level AA. — owner, 2026-11-17

### 1.2 Must every product honour a person's reduced-motion setting?
- **Why it matters:** Way 2 asks for motion and 3D pushed as far as they go, and heavy motion can
  make a product unusable for a person with a vestibular disorder. Proposed entry,
  `reduced-motion-honoured`: where the person's system asks for reduced motion, a product replaces
  movement and 3D camera motion with a fade or a static state, and every function still works. WCAG
  2.2 places this at Level AAA (2.3.3), so a Level AA answer to § 1.1 would not ground it. Without an
  answer, the fence says nothing about reduced motion.
- **What was searched:** the same three places as § 1.1. None of them mentions reduced motion.
- **Answer:** Yes. Every product honours the reduced-motion setting, as the proposed entry `reduced-motion-honoured` states it. — owner, 2026-11-17

## 2. Choices to confirm

### 2.1 An effect is never the only thing that says what happened
- **Written into the document:** the entry `effect-not-sole-carrier`: "No product shows a state, a
  change or an outcome only through an effect. … Whatever an effect signals is also on screen as
  text or as a static mark. That text or mark stays visible after the effect has ended."
- **Grounds:** `system/michi.md:21-22`, "A person can still see what the product does and use it."
  The step from that sentence to this limit is the CDO's reading: an effect that ends takes its
  signal with it.
- **If overridden:** the entry leaves the fence, and so does its row in
  `system/experience/visual_voice_contract.md`. The verbal half then owes no counterpart entry. A
  product could then signal success or failure with a glow alone.
- **Confirm or override:** Confirm. — owner, 2026-11-17
