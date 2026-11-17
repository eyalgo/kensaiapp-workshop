# Voice direction — kensaiapp-workshop

**Status:** Settled
**Owner:** Content Manager
**Version:** 2 — the owner confirmed every line and answered that products are not written to be translated, so § 6 now says each product decides.

## 0. What governs this file

The rules this document is authored under are `<CORE>/doctrine/setup/setting_up_an_instance.md`
§ The three rules. Read them there. Nothing in this file repeats them, and a copy that disagrees is
a bug in the copy (`<CORE>/doctrine/governance/single_source.md`).

## 1. Overview

This document says how every product in this instance sounds. A run that writes a product's own words
reads it when no limit in `system/experience/voice_restrictions.md` and no line of the product's own
answers the question in front of it. Each line below carries one marker: `binds`, `may be replaced`,
or none. The three markers are defined in `<CORE>/doctrine/setup/setting_up_an_instance.md` § The
marker vocabulary.

The products here show what Claude design can do, and the instance's second Way says the words stay
plain so that the design stands out (`system/michi.md:21-22`). A person reading a product's words
should come away knowing what happened and what they can do next.

When nothing else decides, take the plainer sentence. It states a fact the system can keep, it names
what the person can do, and it says nothing about how the product looks.

## 2. Voice, tone and address

- **A product's words are plain: a first-time reader needs to look up no word on any screen.** The
  design carries the showcase and the words never compete with it. — `binds`
- **A string states what happened or what the person can do, and does not praise the product, its
  design or its effects.** The words *stunning*, *immersive*, *premium* and *delightful* have no place
  in a product's own strings. — `may be replaced`
- Whether a product speaks as *we* or as the product, whether it addresses the reader as *you*, and
  how warm or formal it is: n/a. This instance sets nothing here, so each product decides.

## 3. Terminology

n/a. This instance sets no shared vocabulary, so each product decides its own terms. A product's terms
come from its own definition documents and not from this layer.

## 4. Message patterns

n/a. This instance sets no shared shape for a failure, an empty state, a state in progress, a state
partly done or a recovery. Each product decides. The one rule that already applies to every product's
messages is in the fence: where an effect shows a state, words say it too
(`effect-not-sole-carrier` in `system/experience/voice_restrictions.md`).

## 5. Reading bar and text accessibility

The requirements text carries for readers using assistive technology are in the fence, under
`wcag-2-2-aa` in `system/experience/voice_restrictions.md`. This document adds nothing to them.

The reading level products write to: n/a. This instance sets no number. The line in § 2 on plain words
is the shared answer, and each product decides whether it needs a stricter one.

## 6. Localization

n/a. The owner answered that products are not written to be translated, and that each product decides
for itself (`system/experience/trail/voice/cycle-2.md` § 1.1). This instance sets no source-language
rule for translation.

---

## Voice Review Notes

- **RN-1:** "A product's words are plain" is marked `binds` — *because* the owner declared plain words
  of every product, so the instance needs one answer across products: a shared identity a reader
  would notice breaking. The test, no word a first-time reader would have to look up, is this seat's
  way of making the declaration checkable. The owner confirmed the line and its marker
  on 2026-11-17 (`system/experience/trail/voice/cycle-2.md` § 2.1). *(re: § 2; source: citation,
  `system/michi.md:21-22` and `kensaiapp.md` § What this is about)*
- **RN-2:** "A string states what happened … and does not praise the product" is marked
  `may be replaced` — *because* `kensaiapp.md` says the showcase is the design and not the wording,
  and Way 2 says the words stay plain. Neither says a product may never praise itself, so a product
  starts here and may choose otherwise on purpose. The four example words are the ones the instance's
  writing bar already names for its own documents (`system/doctrine/writing_bar.md` § 1.5, rule 4), and
  a product string is not that bar's subject. The line was this seat's reading, and the owner confirmed
  it and its marker on 2026-11-17 (`system/experience/trail/voice/cycle-2.md` § 2.2). *(re: § 2; source: citation,
  `system/michi.md:21-22` and `kensaiapp.md` § What this is about)*
- **RN-3:** Address, tone, terminology, message patterns and reading level are declared as left to each
  product — *because* no owner statement, regulator or instance standard names a shared answer, and a
  voice nothing grounds is harder to remove once products inherit it. The owner confirmed the call on
  2026-11-17 (`system/experience/trail/voice/cycle-2.md` § 2.3). *(re: §§ 2 to 5; source: owner
  answer, `system/experience/trail/voice/cycle-2.md` § 2.3)*
- **RN-4:** § 6 states no rule, marked `n/a` — *because* the owner answered that products are not
  written to be translated and that each product decides, and a localization rule here would bind
  every product against that answer. This replaces version 1's "not known". *(re: § 6; source: owner
  answer, `system/experience/trail/voice/cycle-2.md` § 1.1)*
- **RN-5:** Version 2 changes no line of §§ 2 to 5 — *because* the owner confirmed each one, so only
  the awaiting-owner wording and the status moved. *(re: §§ 2 to 5; source: owner answer,
  `system/experience/trail/voice/cycle-2.md` §§ 2.1 to 2.3)*
