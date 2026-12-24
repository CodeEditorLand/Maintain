//! # Console::Dispatch::Graph::Endpoints: Endpoints category router
//!
//! ## Contract
//!
//! - Declares the `Endpoints` children of `Console::Dispatch::Graph`:
//!   `Ports`, `Port`, `Routes`, `Route`; each is read from
//!   `Graph/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Ports.rs"]
pub mod Ports;

#[path = "Port.rs"]
pub mod Port;

#[path = "Routes.rs"]
pub mod Routes;

#[path = "Route.rs"]
pub mod Route;
