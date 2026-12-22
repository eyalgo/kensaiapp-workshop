# Threats — ka-desk

The trust boundaries and threat classes of ka-desk, read by its security review.

## Trust boundaries

- **A journey server's standard output → the `journey_server` adapter.** The text that runs wrote into journey files (names, questions, reasons, paths, a launcher's output) crosses into ka-desk here, one JSON-RPC message per line (`nfdr.md` QC-17, QC-39).
- **The page in the web view → the core.** The page draws journey text and sends the core commands, and it may send only ka-desk's own commands (QC-26).
- **A folder the owner chooses → ka-desk.** A folder chosen as an instance is handed to a server, and one chosen as a core is checked for the two entries of its start contract before any of it runs (QC-20, QC-21).
- **An instance's `.env` file → the `instance_core` adapter.** The file may hold secrets beside its `CORE=` line, and only that line's value crosses (QC-22, QC-41).
- **The output of the owner's login shell → the `login_environment` adapter.** The owner's shell files write it, and only `PATH`, read between ka-desk's markers, crosses (QC-43).
- **The folders on that `PATH` → the `tool_finder` adapter.** Files found there are looked at and never run (QC-44).
- **The settings file → the `settings_file` adapter.** It is read at start and may have been edited or damaged outside ka-desk (QC-29).
- **ka-desk's own environment → `src/main.rs`.** `PATH` and `HOME` are read at start, in the composition root only (QC-25).
- **The two font hosts → the page.** Styles and fonts come from `https://fonts.googleapis.com` and `https://fonts.gstatic.com`, and from nowhere else on the network (QC-19, QC-30).
- **In the test build only, the loopback bridge and the three `KA_DESK_TEST_*` variables → the core.** A release build holds neither (QC-25, QC-28).

## Threat classes

- **Markup or script injected through journey text.** Text a run wrote is drawn by a page that can ask the core for moves, so markup that ran in the page could press moves in the owner's place. Look for any path that inserts journey text as HTML or evaluates it (QC-18, QC-19).
- **A malformed or hostile server answer.** An answer of the wrong shape reaching the domain, or being half used (QC-17).
- **A secret leaking.** A value from an instance's `.env`, from a shell file or from ka-desk's environment reaching the screen, the system log, standard error, the settings file or a commit (QC-22).
- **Opening a path ka-desk was handed.** A path a server returns being read, written or listed, or an instance folder being read beyond what QC-41 names (QC-20).
- **Running code from an unchecked folder.** A chosen core, or a file on the `PATH`, being run when it does not hold what ka-desk expects, or a git stub being run (QC-21, QC-44).
- **The page exceeding its reach.** The page sending a command that is not ka-desk's own, choosing the help destination, or gaining a `shell`, `fs`, `http`, `process`, `opener` or `updater` permission (QC-26, QC-27).
- **A listening socket or an unexpected connection.** A release build that listens on a port, or a connection to any destination but the two font hosts, an update check included (QC-28, QC-30).
- **A dependency with a known advisory, or one added without a reason.** A critical advisory that reaches ka-desk left unfixed, or a crate or package added without being named in a design (QC-23, QC-24).
