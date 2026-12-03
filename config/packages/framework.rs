//! The framework's configuration, read from the environment (`.env`, then
//! `.env.local`, `.env.$APP_ENV` and the process environment):
//!
//! - `APP_ENV`: `dev`, `test` or `prod`; it picks the log recipe (see
//!   `monolog.rs`);
//! - `APP_DEBUG`: `1` shows the detail of a 500 error in its response;
//!   unset, it is `0` in `prod` and `1` elsewhere;
//! - `LOG_LEVEL`: the log filter, for example `info` or `app=debug`.
//!
//! Optional parts are Cargo features of `symfony` in `Cargo.toml`:
//! `monolog` and `stopwatch` are on by default; in debug mode the stopwatch
//! times each request. `profiler` is off: turn it on for local development
//! only (`features = ["profiler"]`), never in a production build. It
//! profiles each request in debug mode and writes the profiles under
//! `var/cache/<env>/profiler` (`$APP_CACHE_DIR` when set), with full URLs,
//! headers, error messages and log fields; `bin/console debug:profiler`
//! reads them.
//!
//! A package that takes configuration adds its file next to this one.
