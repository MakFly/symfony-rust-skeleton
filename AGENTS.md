# symfony-rust-skeleton

Application skeleton and `symfony new` of symfony-rust, a Rust backend
framework that keeps Symfony's conventions (kernel, compiled
service container, Doctrine-like persistence, Messenger, console, WebTestCase)
and moves their checks from runtime to compile time.

- Tracker: OpenTrack project SFR (team DEV). The project note
  "PRD : Symfony Rust, backend" is the product spec. Each story's acceptance
  checkboxes and "Dépendances" section are the contract.
- Backend only: no Twig, Form, AssetMapper or Symfony UX. Two pages are
  HTML, both in the framework: the web profiler and the 404 page.
- No real users: no shims, no compatibility code, no migration of old formats.

## Stack

- Rust stable, edition 2024. Tokio, axum, tower.
- Persistence: sea-orm under a Doctrine-like layer (`#[entity]`,
  `Repository<T>`, explicit transactions, no Unit of Work). v0.1 databases:
  PostgreSQL and SQLite.
- Crate prefix `symfony`. Nothing is published to crates.io.

## Layout

- The repository root is the application skeleton, like
  `symfony/skeleton`: `bin/`, `config/`, `src/`, `tests/`, `migrations/`,
  `build.rs`, and a `Cargo.toml` that is both the application's package and
  the workspace. `symfony new` (`installer/`) copies it into a project; the
  project's `AGENTS.md` is `installer/AGENTS.md`, which also holds the
  application's conventions.
- The framework lives in https://github.com/MakFly/symfony-rust-framework.
  `Cargo.toml` depends on it through git and `Cargo.lock` pins its commit:
  `cargo update -p symfony` moves to the latest one.

## Checks

Run all three before calling a change done:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Rules

- Code, comments, commit messages and repo docs in English. OpenTrack text
  in French.
- Rust tests only: one focused test per acceptance criterion. Every
  compile-time promise ("ne compile pas") has a frozen-message test: a
  `trybuild` case with its `.stderr`, or, for errors raised by a build
  script (which trybuild cannot run), a fixture crate built with
  `cargo check` whose normalized stderr is compared to an `expected.stderr`.
- Crates allowed without asking: tokio, axum, tower, tower-http, hyper, http,
  serde, serde_json, syn, quote, proc-macro2, thiserror, sea-orm,
  sea-orm-migration, clap, dotenvy, regex, tracing, tracing-subscriber,
  tracing-appender, askama, reqwest, lettre, redis, lapin, aws-sdk-sqs, aws-sdk-sesv2,
  croner, argon2, password-hash,
  bcrypt, subtle, tower-sessions, uuid, trybuild, linkme or inventory, and one
  date crate. Any other crate needs the owner's approval first.
- Servers and workers run only inside tests, on an ephemeral port, and stop
  with the test. Never leave a process running.
- Never print a secret. `.env.local` and `.env.*.local` stay out of git.
- Branches: `feat/sfr-<number>-<slug>`, one worktree each under
  `.worktrees/<branch-slug>` (git-ignored), merged into `main` without
  rewriting history. `origin` is
  https://github.com/MakFly/symfony-rust-skeleton (public): push only when
  the owner asks.

## Build cache

- Each worktree builds into its own `target/`, deleted with the worktree by
  `git worktree remove`. Remove a worktree as soon as its branch is merged.
- `[profile.dev]` keeps line tables only, and no debug info for
  dependencies: do not raise it.
- After each merge, with no build running, run `scripts/cargo-gc.sh` in the
  main checkout: it runs `cargo clean` when `target/` exceeds 8 GiB.
- No em dash or en dash in any file or message.
