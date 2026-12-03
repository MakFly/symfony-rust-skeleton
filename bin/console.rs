//! `bin/console`: `serve`, `debug:container`, `debug:router` and the
//! application's commands.

fn main() -> std::process::ExitCode {
    symfony::run(app::routes())
}
