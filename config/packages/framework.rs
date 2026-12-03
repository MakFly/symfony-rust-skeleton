//! The framework's configuration, read from the environment (`.env`, then
//! `.env.local`, `.env.$APP_ENV` and the process environment):
//!
//! - `APP_ENV`: `dev`, `test` or `prod`; `prod` logs JSON lines;
//! - `APP_DEBUG`: `1` shows the detail of a 500 error in its response;
//!   unset, it is `0` in `prod` and `1` elsewhere;
//! - `LOG_LEVEL`: the log filter, for example `info` or `app=debug`.
//!
//! A package that takes configuration adds its file next to this one.
