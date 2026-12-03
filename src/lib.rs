//! The application. `config/` lives next to `src/` and is included here, so
//! the container's build script sees the services and parameters it declares.

#[path = "../config/packages/framework.rs"]
pub mod framework;
#[path = "../config/packages/monolog.rs"]
pub mod monolog;
#[path = "../config/routes.rs"]
pub mod routes;
#[path = "../config/services.rs"]
pub mod services;

pub mod command;
pub mod controller;
pub mod entity;
pub mod event_subscriber;
pub mod kernel;
pub mod message;
pub mod message_handler;
pub mod repository;
pub mod security;
pub mod service;

pub use kernel::{Container, Kernel};
pub use routes::routes;
