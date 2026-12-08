# Finding — the refine queue stops before the card derivation it cannot name

Found by the Principal PM's `nemawashi-refine` run for ka-desk on 2026-12-08. This records the
queue-entry consequence of the missing card move described in
`docs/findings/2026-11-19_a-card-change-a-settled-nfdr-names-has-no-next-move-that-starts-it.md`;
the checks below establish this occurrence directly.

## Checked

- `system/projects/ka-desk/project.md:L10-L14` still carries the Python test default, an undecided
  Behave placeholder and blank languages; `products/ka-desk/docs/nfdr.md:L517-L522` decides Behave
  and its browser route, and `products/ka-desk/docs/SDD.md:L118-L126,507-L507` requires card derivation.
- `preview_launcher(build-idea, ka-desk)` exited 1 with: “build-idea: project ka-desk has not made its
  Behave call, so the launch stopped and wrote nothing into the product.” Its reason names the card
  value `behave | none — <reason>` and says `product-card` copies the call from the NFDR.
- `<CORE>/tools/pin_run.sh:L390-L410,453-L460` implements that refusal.
- The refine method's closed next-move set has no card-derivation kind
  (`<CORE>/../skills/principal-pm/.claude/skills/nemawashi-refine/prompts/rich.md`, § Name what comes next).

## Consequence and recovery

The queue cannot enter the report's companion sweep even though that sweep's own launcher is exempt
from this guard (`<CORE>/tools/pin_run.sh:L269-L274`). Adding a free-form card command to the report's
closed table would violate its parser contract (the refine method, § Name what comes next).

The existing recovery command is `<CORE>/launchers/product-card/launcher.sh ka-desk`; it derives the
card and then places the product skeleton (`<CORE>/launchers/product-card/launcher.sh:L28-L37,100-L100`).
This run does not launch that separate operation. The machinery owner must decide how the queue
carries the prerequisite; this finding proposes no new command or guard bypass.
