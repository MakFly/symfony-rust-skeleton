# Symfony Rust skeleton

![CI](https://img.shields.io/badge/CI-inactive-lightgrey)
![Rust](https://img.shields.io/badge/rust-stable%20%7C%20edition%202024-orange)
![Status](https://img.shields.io/badge/status-experimental-yellow)

The application skeleton of [Symfony Rust](https://github.com/MakFly/symfony-rust-framework),
a Rust backend framework with Symfony's conventions, and `symfony new`, the
command that copies it into a new project. Like `symfony/skeleton`, the
repository root is the application.

> [!WARNING]
> Experimental. The framework is not published on crates.io: the skeleton
> depends on its git repository.

## Create a project

```bash
git clone https://github.com/MakFly/symfony-rust-skeleton
cd symfony-rust-skeleton
cargo run -p symfony-installer -- new ../mon-api --rust
cd ../mon-api
cargo run --bin console -- serve
```

`serve` listens on http://127.0.0.1:8000 and answers `GET /health`. The
generated project is named after its directory, has its own `.env`
(`APP_ENV=dev`) and an `AGENTS.md` with the application's conventions.

## Commands

Run from the project directory:

```bash
cargo run --bin console -- serve            # http://127.0.0.1:8000, GET /health
cargo run --bin console -- serve --watch    # same, rebuilt and restarted on each change
cargo run --bin console -- debug:router     # the routes
cargo run --bin console -- debug:container  # the services
```

## Layout

| Path | Contains |
|---|---|
| [`bin/console.rs`](bin/console.rs) | The only binary: `serve`, `debug:*` and the application's commands |
| [`config/routes.rs`](config/routes.rs) | The route table: every controller is listed here |
| [`config/services.rs`](config/services.rs) | Parameters read from the environment |
| [`config/packages/`](config/packages) | One file per package: `framework.rs`, `monolog.rs` |
| [`src/controller/`](src/controller) | `#[route]` handlers |
| [`src/service/`](src/service) | `#[service]` structs, autowired by type |
| [`src/command/`](src/command) | Console commands |
| `src/entity/`, `src/repository/`, `src/message/`, `src/message_handler/`, `src/event_subscriber/`, `src/security/` | Empty modules, ready for their components |
| [`build.rs`](build.rs) | Generates the service container at compile time |
| [`tests/app.rs`](tests/app.rs) | Functional tests with the test client |
| [`installer/`](installer) | `symfony new`; not copied into projects |

The service container is checked when the project compiles: a missing or
ambiguous dependency is a compile error, not a runtime one.

## Development

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

The installer's tests generate a project, build it and query its server.
`cargo update -p symfony` moves the skeleton to the framework's latest
commit. Contributor rules are in [AGENTS.md](AGENTS.md).

No CI runs yet: the checks above run locally.

## License

No license has been chosen for this repository yet.
