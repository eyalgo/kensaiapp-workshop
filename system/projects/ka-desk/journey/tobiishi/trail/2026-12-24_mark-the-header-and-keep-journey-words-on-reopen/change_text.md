# Change Text — Mark the header when the walks reading goes or comes back, and keep the journey reading's lines through the same project opened again

**Date:** 2026-12-24
**Category:** feature
**Behaviour:** changing

---

## Text

These are the exact words of the two new marks this change puts on an open project's header. Only
these two strings are new. The journey reading's lines that this change keeps through the same project
opened again keep their words as they stand, and the window title gets no mark.

### Beside the header's state words

Each mark stands beside the header's state words, "Walk running" or "State cannot be shown yet", and
never replaces them. It reads the same while motion runs and while it is stopped. It is not announced.

**The withdrawal mark: KensaiApp's journey server has stopped giving which walks are running**

> Which walks are running is no longer given by KensaiApp's journey server. ka-desk first said so here · {age}

`{age}` is how long ago ka-desk first showed this mark in the header. It is written the way every age
on the project view is written: `just now`, `{n} min ago`, `{n} hr ago`, `1 day ago` or
`{n} days ago`. It is the only variable part.

When the person sees it: the header's state words no longer come from that reading. The owner can't
act on this. The mark stays until the reading is given again or the owner switches project.

**The return mark: the server gives which walks are running again, and the header's words come from it**

> Which walks are running is given again by KensaiApp's journey server. ka-desk first said so here · {age}

`{age}` is how long ago ka-desk first showed this mark in the header, written as for the withdrawal
mark. It is the only variable part.

When the person sees it: the header's state words come from that reading again, whatever they read,
including "State cannot be shown yet". The owner can't act on this. The mark stays until the next
change of the header's words or the owner switches project.

---

## Wording decisions

- **Both marks reuse the sentences the product already shows for these two events in "Running now".**
  That part already reads "Which walks are running is no longer given by KensaiApp's journey server."
  and "… is given again by KensaiApp's journey server." Writing the header's marks in the same words
  keeps one wording for one concept. Those sentences already meet every word rule the spec sets for
  these marks. Neither says a walk started or stopped. Neither can be read as the "Updated" mark,
  names nothing the journey gives a name to, or, for the return mark, says "state".
- **The age qualification reads "ka-desk first said so here", not the "Running now" lines' "ka-desk
  first said so".** The header's age and the "Running now" line's age can count from different
  moments. The return mark waits for the first view whose header words come from the reading's
  answer, but the "Running now" line is dated from the listing. With identical sentences, one screen
  could show "ka-desk first said so · just now" in the header and "ka-desk first said so · 2 min ago"
  in "Running now" for the same return. That pair would contradict itself. "here" makes each age true
  of the place it stands in. It also tells the two strings apart for anyone comparing them.
- **The marks say what the reading did, not that the state "cannot be shown" or "is shown again".**
  That was the request's phrasing. The return mark can stand beside "State cannot be shown yet" when
  no walk is running, so "shown again" there would contradict the words beside it. The spec settles
  this (its Locked Answers, Gap 4), and the words follow it.
- **The server is named in full, as KensaiApp's journey server, and no cause is given.** The
  standard's terminology fixes that name, and its voice forbids a guessed cause for something
  unavailable. Neither mark says why the server stopped or started giving the reading.
- **The marks are not shortened to fit the header.** They are longer than "Updated · {age}". The
  standard says a meaningful label is not shortened to preserve a layout, and that the text wraps or
  reflows instead.
- **A tension the words leave as the spec set it.** Suppose the server lists the reading again but
  its answer can't be used yet. Then "Running now" already reads "given again", while the header keeps
  the withdrawal mark until a usable answer arrives. The spec chose that timing (Locked Answers,
  Gap 2), so it is not this text's to change. "here" keeps each mark's claim tied to its own place.
- **Banned-word check run, with no hits.** Both strings were checked, word by word in any case,
  against the spec's list: started, stopped, ended, finished, done, new, updated, changed, change,
  step, run, station, seed and file. The return mark was also checked for "state". The standard's
  rejected and banned terms were checked too, as were the words QA's scenarios forbid ("specs",
  "plan" and the project's name). Each string ends in " · {age}" with no final period, has only one
  variable, and has a word directly before " · ", which is the shape QA's scenarios find a mark by.
  The product has no separate vocabulary check yet. The word tests this change's design adds will
  check these two strings.

---

## Findings for the Content Manager

- **The two header marks, beside the "Running now" lines that report the same withdrawal or return.**
  The missing rule: how to qualify a mark's age when one screen reports the same observation in two
  places, and the two places can date it from different moments. The standard says to qualify an age
  as when ka-desk first showed the difference. It does not say whether two places count as one first
  showing or two. Meanwhile, each header mark says "ka-desk first said so here", so its age is that of
  its own place, and the "Running now" lines keep their words.
