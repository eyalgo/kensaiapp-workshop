A task, drawn as a slab with thickness. Thickness is priority, the pointer tips it by up to `tilt-card`, and a sheen follows the cursor.

**You provide:** the title (a link to the task), the priority word, the assignee, the due date, the overdue state, and the one action that moves it forward.

- Thickness: 2px low, 4px medium, 7px high, 10px critical, drawn in `surface-3` under the slab. The priority word is always on the card as well.
- Hover and keyboard focus lift the slab with `ease-spring` over `dur-fast` and deepen its shadow from `lift-1` to `lift-2`.
- The slab stops tipping while focus is inside it, so text you are acting on holds still.
- An overdue slab takes an `alarm` border that breathes on `dur-loop`, and shows the word "Overdue" with a dot. It is the one foreground loop a view may have.
- Closed slabs (done, cancelled) sit at `z-sunk` at 70 percent opacity and offer "Reopen".
- Under reduced motion: no tip, no sheen travel, no breathing border. The lift becomes an instant change.
