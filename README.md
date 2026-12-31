# kensaiapp-workshop

The instance where KensaiApp is shown at work. KensaiApp's roles run real projects here, and
everything they leave stays as they left it: the seeds, the stations, the change units, the halts
and the fixes. Nothing is staged or tidied afterwards.

> **This is a showcase of KensaiApp's output, not a release of KensaiApp.** It is public so anyone
> can read it. It is not meant to be cloned and run as a KensaiApp instance. The shared machinery it
> runs on lives in KensaiApp's private development instance, and the work here may use features
> that are not public yet. KensaiApp itself is at https://github.com/eyalgo/kensaiapp.

## The projects

| Project | What it is | Product |
|---|---|---|
| tracker18 | tracker17 rebuilt on a new design system: the same task tracker, with a surface built to show what Claude design can do. In progress. | `products/tracker18` |
| ka-watch | A local web page that shows every on-call session on your computer and what each one is saying. In progress. | `products/ka-watch` |
| tracker17 | A small task tracker you run on your own machine and use in your browser, built entirely by KensaiApp. Finished, and kept as the record. | `products/tracker17` |
| swe-benchmark-poc | Ten issues from SWE-bench Verified, each worked by KensaiApp from the issue to a sealed patch. | `products/swe-benchmark-poc` |

Each product's own README says what it is and, for the two trackers, how to run it from a clone.
The products need nothing from this instance's machinery.

## Where to look

- **What this instance is:** `kensaiapp.md`.
- **The Ways it steers by:** `system/michi.md`.
- **A project's journey:** `system/projects/<name>/journey/`. Seeds are under `nemawashi/`, stations
  under `shukuba/`, change units under `tobiishi/`. Each has a `trail/` for the ones that are done.
- **A project's definition and finish line:** `system/projects/<name>/finish_line.md`, and the
  product's `docs/`.
- **What went wrong in KensaiApp itself:** `docs/findings/`, one file per defect found while working
  here.
- **Who did what:** `git log`. Each commit's `Role:` line names the seat that made it, and `Product`
  marks the owner's own decisions.

## How it is put together

This instance carries no copy of KensaiApp's shared rules. Its `.env`, which is not tracked, names
the host instance whose shared core it reads, and a session's start hook resolves `<CORE>` to that
path. `.claude/settings.json` and the three journey-seat links under `.claude/` point at that host on
the owner's machine, so they resolve nowhere else.

## Licence

MIT, in `LICENSE`.
