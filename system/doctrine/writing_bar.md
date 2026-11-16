# Writing bar — kensaiapp-workshop

**Status:** Draft
**Owner:** Content Manager
**Version:** 1.2.0 — folds the owner's second answer: every rule in §§ 1.2 to 1.5 now binds the body of a commit message.

## 0. Where this sits

This is the bar for every document kensaiapp authors in this instance. How wide that runs, and what a
writing bar reaches and does not reach, belong to
`<CORE>/../skills/content-manager/.claude/skills/kensaiapp-writing-bar/prompts/rich.md`. Read them
there. This document neither restates them nor changes them.

Nothing sits underneath this document. A rule that is not written here is not a rule of this instance.

## 1. The bar

Every rule in §§ 1.2 to 1.5 also binds the body of every commit message made in this repository. In a
commit, the subject line stands as the title that § 1.2 rule 1 reads past. The subject line and the
trailers are not held to this bar, because what a commit message carries is
`<CORE>/doctrine/governance/commit_format.md`'s.

### 1.1 Who the reader is

Every document here has two readers, and it is written for both.

- **A stranger who cloned this public repository.** They were not in the conversation that produced
  the document. They know only what the repository holds. They owe the instance nothing, so a page
  that makes them work to follow it loses them.
- **An agent run that loads the document cold in order to act.** It has the files and nothing else.
  It acts on what a sentence says, not on what its author meant.

The stranger sets the higher bar. A document a stranger can follow is one an agent can act on, but an
agent can act on shorthand a stranger cannot read. Where the two pull apart, write for the stranger.

### 1.2 The prose rules that reader needs

Each rule can be checked by reading one document and nothing else.

1. **The opening says what the document is for.** The first paragraph of prose after the title and
   any header fields says what the document is. It also says what its reader can do with it, or what
   it decides. An opening that starts with history, a status note or a table of contents fails.
2. **A heading says what its section says.** Read on its own, a heading tells the reader what the
   section states or decides. A heading that is one generic word, such as *Notes*, *Details*,
   *Background*, *Misc* or *Other*, fails. A heading that the document's template fixes is the
   template's, and this rule does not reach it.
3. **One name per thing.** Once a document names a thing, it uses that name for it every time. A
   second name used for variety fails. So does one word used for two different things.
4. **A KensaiApp term is explained where it first appears.** The first time a document uses one of
   KensaiApp's own names, the same sentence or the next does one of two things. It says in plain words
   what the name means, or it names the file that defines it. KensaiApp's own names include a journey
   term such as 宿場 Shukuba or 飛び石 Tobiishi, a role, and a skill.
5. **No label the reader has to decode.** An abbreviation is spelled out at its first use. An ID,
   such as a commit hash, a change key or an item number, is never the only name for its thing. The
   sentence that carries it also says what it is.
6. **One idea per sentence, and no sentence over 35 words.** The count leaves out a quoted string, a
   path, a command and anything in code formatting. A sentence that needs more words is split into
   two.
7. **Exact things are written exactly.** A path, a command, a file name, a commit trailer or a quoted
   string is written in code formatting, exactly as it stands on disk or is typed, so a reader can
   copy it. A path is written from the instance root, or from `<CORE>` for the shared rules. What a
   path in a record may not name is `<CORE>/doctrine/governance/records_name_no_machine.md`'s.

### 1.3 How the binding words bind

- **must**, **never**, **do not** and **only** state a requirement. A document that breaks one has a
  defect.
- **may** states a permission. Doing the thing and not doing it both meet the bar.
- **should** states a recommendation. A document may depart from one, and where it does, it says why
  in the same place. A departure with no reason given is a defect.
- A sentence that means a requirement uses a requirement word. A **should** is never read as a
  requirement, so a writer who means one writes **must**.
- **can** says what is possible, and **will** says what happens. Neither states a requirement or a
  permission.
- These words bind in ordinary lower case. Capital letters add nothing to them.

### 1.4 How a claim declares its kind

A reader can always tell which of three kinds a sentence is.

- **A fact** names where it was checked: a file and section, a commit, or a command and what it
  printed. How a citation is written is `<CORE>/doctrine/governance/single_source.md`'s. A fact that
  can change over time also carries the date it was checked, as in "measured 2026-11-16".
- **Reasoning** shows its steps. It names the facts it stands on and joins them to its conclusion with
  a linking word, such as *because*, *so* or *which means*. An inference is marked as one, with words
  such as "this suggests" or "most likely".
- **A choice its owner has not confirmed** says so where it appears. It is marked "proposed" or
  "awaiting the owner", or it points at the file where the owner will answer it. It is never written
  as though it were settled.

A sentence that is none of the three is not written. Where the author does not know something, the
document says "not known" and names the check that would find out.

In a commit body, a fact about what that commit changes was checked against the commit itself. It
names no further source, and the commit's own date is the date it was checked. Any other fact in a
commit body names its source, and its date where it can change, as above. This reading is proposed and awaiting the owner in
`system/doctrine/writing_bar_open_issues.md`.

### 1.5 What this instance's own subject adds

1. **This bar holds a document's own sentences, never what a product shows its users.** A rule that
   could be met by changing the product instead of the sentence does not belong in this file. What a
   product says to the people who use it is that product's `CONTENT.md`'s.
2. **A record says what happened, as it happened.** This holds for a document that reports an
   outcome, such as a finding, a review or the report of a run that stopped. It states a failure, a
   halt, a reversal or a mistake in plain words, in a sentence of its own. "The suite failed", "this
   was wrong" and "the run stopped before the merge" meet the rule. A softened stand-in used in place of
   saying what failed breaks it. "Needs follow-up", "partially landed" and "minor issue" are such
   stand-ins.
3. **Every pointer leads somewhere the reader can open.** A document points only at what a stranger
   holding this repository can reach. That is a file in this repository, the public KensaiApp, or a
   public web address. A document never names a private repository, instance or document as a source.
   Where such a source mattered, the document says what it held, in its own words.
4. **A visual effect is described by what it does.** A document that describes depth, 3D, motion or
   another effect says what moves or changes. It also says what the person can still see and do while
   the effect runs. An evaluative word, such as *stunning*, *immersive*, *premium* or *delightful*, may
   stand beside that description and never in place of it.

## 2. Deliberate absences

- **The domain doctrine adds no wording rule.** `system/doctrine/kensaiapp_doctrine.md` binds no
  wording today, so § 1.5 carries no rule taken from it. The rules in § 1.5 come from the instance's
  identity and from the Ways it steers by, which `system/michi.md` declares. The owner confirmed
  this absence on 2026-11-17 and directed that once the domain doctrine is written, this bar is run
  again against it.

## 3. Review notes

- **§ 1.1, the reader.** Ground: `kensaiapp.md` § What this is about, which says the instance is
  public as it stands and every commit is written to be read. Also `system/michi.md` Way 1,
  `show-it-real`, which says a stranger who clones the instance should see how the work was done.
  The identity's phrase "a stranger who owes the instance nothing" is said there of the products'
  words. This bar takes the same reader for documents, because they sit in the same public
  repository. The agent reader is the floor the authoring prompt names. Source: citation.
- **§ 1.2, rules 1, 2, 3, 5 and 7.** Ground: the writing craft this seat holds, as stated in the
  Federal Plain Language Guidelines (Plain Language Action and Information Network, United States)
  and ISO 24495-1:2023, *Plain language — Part 1: Governing principles and guidelines*. Rule 2 leaves
  template-fixed headings alone, because what a document must contain is its template's. Source:
  citation.
- **§ 1, commit bodies.** Ground: two owner answers of 2026-11-17. The first says the body of a
  commit message is held to the bar's prose rules, because this repository is public and a stranger
  reads `git log` as much as any file. The second widens that to every rule in §§ 1.2 to 1.5, for the
  same reason. The answers name the body, so the subject line and the trailers stay out of reach. The
  line that makes the subject the title for § 1.2 rule 1 is this seat's reading, so that rule can be
  checked on a commit. In version 1.1.0 this paragraph sat in § 1.2 and reached § 1.2 only. It moved to
  the top of § 1 because it now reaches four sections, and § 1.2's heading names only one. Source:
  owner answers, `system/doctrine/trail/writing_bar/cycle-1.md` § 1.1 and
  `system/doctrine/trail/writing_bar/cycle-2.md` § 1.1.
- **§ 1.2, rule 4.** Ground: the stranger reader in § 1.1. KensaiApp's own names, many of them
  Japanese words, are the largest decoding cost a stranger meets here. Naming the defining file is
  allowed so that a short document, such as an idea seed on the journey (`<CORE>/docs/michi_agari.md`),
  meets the rule in a few words. Source: citation.
- **§ 1.2, rule 6.** Ground: the plain-language guidance named above, which asks for short sentences.
  The 35-word ceiling is this seat's call, because that guidance sets no hard limit. The owner
  confirmed the number on 2026-11-17. Source: the Content Manager's call, confirmed by the owner in
  `system/doctrine/trail/writing_bar/cycle-1.md` § 2.1.
- **§ 1.3, the binding words.** Ground: the requirement vocabulary of IETF RFC 2119 and RFC 8174,
  written in plain terms. This bar departs from RFC 8174 on one point: the words bind in lower case.
  That is because this instance's documents, and the shared rules under `core/` they sit beside,
  already write their requirements in lower case. The owner chose on 2026-11-17 to hold this rule
  in this instance only, and not to raise it for every instance
  (`system/doctrine/trail/writing_bar/cycle-1.md` § 2.3). Source: citation.
- **§ 1.4, the three kinds of claim.** Ground: the writing craft this seat holds. A reader who cannot
  tell a checked fact from an inference is misled without anything false being said. The date on a
  changing fact serves Way 1, so a stranger can line the claim up against git history. The owner
  chose on 2026-11-17 to hold this rule in this instance only, and not to raise it for every
  instance (`system/doctrine/trail/writing_bar/cycle-1.md` § 2.4). Source: citation.
- **§ 1.4, facts in a commit body.** Ground: the owner's second answer, which puts § 1.4 over every
  commit body. Read strictly, § 1.4 would fail almost every commit, because a body that says what its
  commit changed names no file or command. The diff and the date are already part of the commit, so
  this seat reads them as the source and the date of such a fact. That reading is this seat's call,
  so it is listed in the companion for the owner to confirm. Source: the Content Manager's call,
  awaiting the owner in `system/doctrine/writing_bar_open_issues.md` § 2.1.
- **§ 1.5, rule 1.** Ground: the authoring prompt's rule that this part always yields the rule that
  sets which way the bar points. Source: citation.
- **§ 1.5, rule 2.** Ground: `system/michi.md` Way 1, which says the halts and the fixes stay as they
  happened. Also `kensaiapp.md` § What this is about, which says a stranger gets a real instance, not
  a tidied demo. A softened word for a failure is the smallest form of tidying. Source: citation.
- **§ 1.5, rule 3.** Ground: `system/michi.md` Way 1, and the owner's call recorded in the commit that
  took a private instance's name out of the identity (`11965bf`). That commit says a visitor to the
  public repository cannot open the name. Source: owner answer, recorded in a commit.
- **§ 1.5, rule 4.** Ground: `system/michi.md` Way 2, `design-to-the-edge`, which says the effects
  serve the product and a person can still see what it does. Also `kensaiapp.md` § What this is about,
  which says the showcase is the design, not the wording. The rule governs only how a sentence
  describes an effect. Which effect a product uses stays with the run that owns that call, per
  `<CORE>/doctrine/governance/where_taste_appears.md`. Source: citation.
