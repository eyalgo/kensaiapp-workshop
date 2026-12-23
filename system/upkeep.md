# Upkeep register

The rule for this register, what it holds and what each row says, is `<CORE>/doctrine/setup/kensaiapp_structure.md` § App-level, at the `system/upkeep.md` entry.

| Task | Rule it serves | Cadence | Last done | Next due | What reminds the owner |
|---|---|---|---|---|---|
| Take chrono off ka-desk's lockfile when a maintained release or a serde_with without its chrono feature lands, or renew the exception by re-recording why ka-desk does not reach chrono | products/ka-desk/checks/deps/advisory_exceptions.toml, entry RUSTSEC-2026-0543 (chrono) | every 7 days while the exception stands (the security step's default window for an unscored advisory) | 2026-12-23, renewal written by the security review of 2026-12-14_start-keyboard-reading-on-the-leading-line | 2026-12-30 | the security step of the next ka-desk change, whose osv-scanner run reports the advisory again and whose find-lapsed call flags the entry |
