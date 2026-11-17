A status as a pill: an indicator that morphs between states, and the status word. The four states are todo, in progress, done and cancelled.

**You provide:** the status. The chip supplies its indicator, colour and word.

- todo: an open ring in `ink-muted`.
- in progress: the ring becomes an arc in `wait` that turns once per `dur-loop`.
- done: the ring closes in `go` and a check draws itself.
- cancelled: the ring fades, a line draws across it, and the word is struck through.
- A change of status morphs over `dur-base` on `ease-snap`: the stroke redraws; nothing is swapped.
- The word is always shown, uppercase in the `label` style. The indicator never appears alone.
- As a control (a `button`), it is 44px tall and announces its new state.
- Under reduced motion the arc does not turn and states change instantly.
