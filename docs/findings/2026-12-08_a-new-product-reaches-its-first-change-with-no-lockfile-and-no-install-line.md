# Finding — a new product reaches its first change with no lockfile and no install line, 2026-12-08

*Found by the owner on 2026-12-08, reading ka-desk's card right after `product-card` wrote it and placed
the skeleton. A finding is never the repair (`core/doctrine/governance/found_while_walking.md`).*

## What happened

`product-card` for ka-desk (commits `80f9ba23`, card and README, and `0c9dbf81`, skeleton) left:

- **Test command:** `cargo test … -p ka-desk-core -p ka-desk-app && cargo clippy … --workspace
  --all-targets -- -D warnings && pnpm --dir products/ka-desk/web exec vitest run`;
- **Dependencies command:** `none`, and **Setup command:** `none`;
- no `Cargo.lock` at `products/ka-desk/`, and no `pnpm-lock.yaml` in `products/ka-desk/web/`.

The web package's test tools (Vitest, TypeScript, Vite, Playwright) are all `devDependencies` of
`web/package.json`, so nothing on the card installs what its own test command runs.

## Why each piece is a gap

1. **No install line for a pnpm product.** `languages/typescript/environment.md` line 33 says the
   product's own dependencies are not the packet's: "The product names their install on its project
   card as its `**Dependencies command:**`, which for a pnpm product is `pnpm install
   --frozen-lockfile`". Line 51 adds that `tsc` reaches the gate only that way. The card skill wrote a
   test command that needs those packages and left the install `none`.
2. **No lockfile, by design, and nothing that makes one.** The skeleton trees leave both lockfiles
   out on purpose. The TypeScript tree's README says a lockfile "does not exist until a product runs
   its first `pnpm install`". The Rust tree's README says "No `Cargo.lock`", while its own gate
   commands carry `--locked` and `rust/toolchain.md` line 80 says "`Cargo.lock` is committed". Both
   packets require a committed lockfile (`typescript/toolchain.md` lines 86–89 too). No step between
   the skeleton and the first change creates and commits one, and the card's test command leaves
   `--locked` off, so the gap is not caught.
3. **`--frozen-lockfile` cannot be written yet.** Filling the install line as the packet says it
   should be would refuse at once, because there is no lockfile to install from.

## What hides it locally

In a scratch copy of the skeleton, `pnpm --dir web exec vitest run` passed with no install run
first. pnpm 11.25.0 installed the packages itself and wrote a `pnpm-lock.yaml`. On the owner's Mac the
missing install line therefore does not show. Whether the gate's container behaves the same was not
checked. With `CI` set, pnpm's default is a frozen lockfile, which would refuse with none present.

## Checked

In the scratch copy, on the owner's Mac, 2026-12-08: `cargo test -p ka-desk-core -p ka-desk-app`
passed, and so did `cargo clippy --workspace --all-targets -- -D warnings`. Cargo wrote a `Cargo.lock`
there. `pnpm exec vitest run` passed (1 test). The gate itself (`gate_suite.py`) was not run.

## Why the skeleton leaves them out

The reason is sound, and it was written for the run that wrote the trees, not for the run that places
them.

- **A lockfile is generated, not authored.** The TypeScript tree's README puts it with `node_modules/`
  and `dist/`: "fabricating one here would be inventing a resolution nobody performed".
- **The run that wrote the Rust tree had no `cargo`.** The Rust tree's README, § *Why no `Cargo.lock`
  ships*: a lockfile "can only be produced by running the resolver, which this run had no `cargo`
  binary to do (`which cargo` returned nothing this session)". A hand-written one would mean guessing
  registry checksums.

Both reasons say a template must not carry a lockfile. Neither says who makes the first real one. The
skeleton launcher copies the trees and commits them, and it runs no resolver. So the step that should
follow, running the resolver once on the owner's machine and committing what it writes, belongs to
no one.

## Repaired here, for ka-desk only

Commit `ddc65372`, by hand at the owner's request. `cargo generate-lockfile` and `pnpm install` wrote
`Cargo.lock` and `web/pnpm-lock.yaml`. The card's `Setup command:` and `Dependencies command:` became
`pnpm --dir products/ka-desk/web install --frozen-lockfile`. The setup line was wrong for where it runs,
and § *The two lines do not run in the same folder* below says how that showed and how it was corrected. Checked after: the frozen install, `cargo
test --locked`, `cargo clippy --locked … -D warnings` and the Vitest run all pass on the owner's Mac.
The card's test command still runs Cargo without `--locked`.

## The repair this finding proposes, for the development instance

1. **The skeleton launcher makes the first lockfile.** After it places a language's tree, it runs that
   language's resolver once, in the product folder, on the owner's machine. That is `cargo
   generate-lockfile` for Rust and `pnpm install --lockfile-only` for pnpm, which resolves without
   filling `node_modules/`. It commits the lockfile in the skeleton's own commit. This keeps the
   templates' rule: the lockfile comes from a resolver that ran, never from a template. Each language
   packet names its resolver command, so the launcher reads it rather than hard-coding it.
2. **A missing resolver is said, not skipped.** When the language's tool is not on the machine, the
   launcher places the tree, does not commit a lockfile, and ends naming the missing tool and the
   one command that finishes the job. A partial skeleton should never read as a complete one.
3. **`product-card` writes the install lines from the packets.** For a language whose packet says the
   product names its own install (TypeScript's `environment.md` line 33), the card gets that install
   as its `Dependencies command:`, and the same install as its `Setup command:`. Each is pointed at
   the unit's folder from the directory that line actually runs in, which today is not the same for
   the two (see below). It never leaves them `none` while the test command runs
   tools only that install provides.
4. **The card's commands match the packet's.** With a committed lockfile, the Cargo commands in the
   test command carry `--locked`, as the Rust tree's own gate table does.
5. **A check catches the gap before the first change.** Before it starts a change, the walk
   checks that each declared language whose packet requires a committed lockfile has one. If not,
   it refuses with the command that makes one. Today the first sign is a setup step refusing inside
   the first change, or no sign at all on a machine where pnpm installs by itself.

Items 1–3 close the gap. Items 4–5 keep it closed.

## The two lines do not run in the same folder

The first change for ka-desk, `add-an-instance-on-first-use`, halted at `development-specs` with
`worktree-not-created`, on 2026-12-08. The worktree tool ran the card's setup line,
`pnpm --dir products/ka-desk/web install --frozen-lockfile`, and pnpm stopped with `ENOENT … lstat
'…/.worktrees/2026-12-08_add-an-instance-on-first-use/products/ka-desk/products'`.

The two tools that run the card's lines start them in different folders:

- `create_change_worktree.py`, `run_setup`, runs `Setup command:` in the **product directory**
  (`command, directory = topology.setup, topology.product_directory`). Its `check_interpreter` also
  says the suite runs there.
- `gate_suite.py`, `_run_card_command`, runs `Test command:`, with `Dependencies command:` in front of
  it, from the **change worktree root**. Its comment says "The card's command is written from the
  product's change worktree root (project_template.md, `Test command:`), so it runs there"
  (`cwd = paths["product_worktree"]`).
- The card template's own note on `Setup command:` says it runs "in the directory Test command: runs
  in". The worktree tool does not do that for an internal product, whose product directory sits below
  the worktree root.

For an internal product, one install command therefore cannot serve as both lines. The ka-desk card
now carries `pnpm --dir web install --frozen-lockfile` as its setup line and keeps
`pnpm --dir products/ka-desk/web install --frozen-lockfile` as its install line (commit `9bfdbfdb`).
The failed run's branch and worktree held no commits and no changes, and they were removed by hand.

**The repair this part proposes.** Settle one directory for every card line and make both tools, the
card template's notes and `product-card` agree on it. Either the worktree tool runs `Setup command:`
from the worktree root, as the template says, or the template says that setup runs in the product
directory and `product-card` writes the two lines differently. Until then, a card that follows the
template's note, as ka-desk's did, halts its first change at specs.
