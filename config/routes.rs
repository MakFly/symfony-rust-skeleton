//! The route table: every controller is listed here. `GET /health` and
//! `GET /ready` are served by `bin/console serve` itself.

use std::sync::Arc;

use symfony::routing::{Routes, routes};

use crate::controller;
use crate::kernel::Container;

pub fn routes() -> Routes<Arc<Container>> {
    routes![controller::home::index]
}
