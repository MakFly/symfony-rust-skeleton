use std::sync::Arc;

use symfony::axum::extract::State;
use symfony::routing::route;

use crate::kernel::Container;
use crate::service::Greeter;

/// The container is the handler's state; `get` only compiles for a type it
/// provides.
#[route(GET, "/", name = "home")]
pub async fn index(State(container): State<Arc<Container>>) -> String {
    container.get::<Greeter>().greet()
}
