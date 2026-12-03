//! Services: `#[service]` structs, built and injected by the container.

use symfony::container::service;

/// Greets on behalf of the application. An example service: the container
/// builds it once and hands it to the `home` controller.
#[service]
pub struct Greeter {
    #[autowire(param = "app_name")]
    app_name: String,
}

impl Greeter {
    pub fn greet(&self) -> String {
        format!("Hello from {}", self.app_name)
    }
}
