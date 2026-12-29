# Cut report — the app's tests take the checked mock for the log port

*Brief: `system/projects/ka-desk/docs/seeds-from-idea/2026-12-29_the-app-tests-take-the-checked-log-mock_brief.md`. 2026-12-29. Outcome: cut.*

## The ask, line by line

| Ask line | Carried by | Or why not |
|---|---|---|
| "Cut a seed that replaces the hand-written log double in the app's tests" | `ka-desk · nemawashi · 2026-12-29_the-app-tests-take-the-checked-log-mock` | — |
| "`RecordingLog` is a hand-written double for the log port, which keeps no state, and it has no contract suite. The shared testing doctrine asks for the checked mock there, and the core crate already generates `MockLog`." | the same seed: its reason, checked against the code and the doctrine, and it holds | — |
| "It is used 37 times across seven of the app crate's test files, which is too big for any one change on the current station." | the same seed: the count, measured again on 2026-12-29 and unchanged. One of the seven is the file that defines the double, so six test files change. | — |

## Upstream items raised

none

## Earlier rulings this ask changes

none

## Could also be cut

none
