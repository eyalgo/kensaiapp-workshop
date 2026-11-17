The travel move: when a task's status changes, its slab flies to the new lane. This is the system's signature motion.

**You provide:** the lanes, the slab, and the status change that triggers the move.

- The slab crosses in `dur-slow` on `ease-glide`. At mid-flight it rises to `z-4` and rolls a few degrees, then lands at its resting depth.
- A trail in the Current gradient follows it and fades on `ease-exit`.
- Lane counts change at the moment of landing, not at the press.
- The button's label changes to the next action as the slab leaves: Start, Done, Reopen.
- The move is interruptible. A second press mid-flight redirects the slab from where it is.
- In a server-rendered app, do this with a cross-document view transition and a `view-transition-name` per task. In a client-rendered app, use a FLIP transition or `document.startViewTransition`.
- Under reduced motion the slab appears in its new lane with a `dur-fast` fade. No flight, no trail.
