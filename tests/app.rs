use std::collections::HashMap;

use app::{Kernel, routes};
use symfony::axum::Router;
use symfony::axum::http::Method;
use symfony::config::Environment;
use symfony::container::Overrides;
use symfony::test::Client;

/// The application booted with the project's `.env` files, if any, and
/// `APP_NAME=test-app`.
fn app() -> Router {
    let real = HashMap::from([("APP_NAME".to_owned(), "test-app".to_owned())]);
    let env =
        Environment::load_from(real, env!("CARGO_MANIFEST_DIR")).expect("the environment loads");
    Kernel::boot_with(env, routes(), &Overrides::new())
        .expect("the kernel boots")
        .router()
}

#[symfony::test(app = app)]
async fn home_greets_through_the_autowired_greeter(client: Client) {
    let response = client.request(Method::GET, "/").await;
    response.assert_response_is_successful();
    assert_eq!(response.text(), "Hello from test-app");
}
