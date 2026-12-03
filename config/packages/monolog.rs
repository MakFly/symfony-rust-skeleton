//! Logs, the equivalent of `config/packages/monolog.yaml`.
//!
//! `bin/console` installs the recipe of `APP_ENV`, writing to stderr: in
//! `dev`, readable lines of every level; in `test`, readable lines only for
//! requests that log an error; in `prod`, JSON lines only for requests that
//! log an error, with their last 50 records. `LOG_LEVEL` filters before
//! the recipe.
//!
//! The channel `app` is always declared. Declare more here, then inject
//! their logger with `#[autowire(channel = "...")] logger: Logger`; an
//! undeclared channel does not compile:
//!
//! ```ignore
//! symfony::log::channels!("mailer");
//! ```
