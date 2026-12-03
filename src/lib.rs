//! The application. `config/` lives next to `src/` and is included here, so
//! the container's build script sees the services and parameters it declares.
//! The directories under `src/` are PascalCase like Symfony's (`src/Controller/`),
//! the modules keep Rust's snake_case names (`app::controller`).

#[path = "../config/packages/framework.rs"]
pub mod framework;
#[path = "../config/packages/monolog.rs"]
pub mod monolog;
#[path = "../config/routes.rs"]
pub mod routes;
#[path = "../config/services.rs"]
pub mod services;

#[path = "Command/mod.rs"]
pub mod command;
#[path = "Controller/mod.rs"]
pub mod controller;
#[path = "Entity/mod.rs"]
pub mod entity;
#[path = "EventSubscriber/mod.rs"]
pub mod event_subscriber;
pub mod kernel;
#[path = "Message/mod.rs"]
pub mod message;
#[path = "MessageHandler/mod.rs"]
pub mod message_handler;
#[path = "Repository/mod.rs"]
pub mod repository;
#[path = "Security/mod.rs"]
pub mod security;
#[path = "Service/mod.rs"]
pub mod service;

pub use kernel::{Container, Kernel};
pub use routes::routes;
