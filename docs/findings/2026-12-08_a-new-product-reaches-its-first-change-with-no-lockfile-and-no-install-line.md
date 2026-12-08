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

## Not repaired here

Two owners. The development instance decides where a new product's first lockfiles get made and
committed, and whether `product-card` fills `Dependencies command:` and `Setup command:` for a pnpm
product. ka-desk's own card and lockfiles are this instance's, and the owner is deciding whether to
fix them by hand.
