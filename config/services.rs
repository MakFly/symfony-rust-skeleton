//! Parameters: values read from the environment once, when the container
//! is built, and injected with `#[autowire(param = "...")]`. Services need
//! no registration: a `#[service]` struct anywhere under `src/` is
//! autowired.

use symfony::config::Config;
use symfony::container::parameters;

#[parameters]
#[derive(Config)]
pub struct Parameters {
    #[env("APP_NAME", default = "symfony-rust")]
    pub app_name: String,
}
