//! # Console::Dispatch::Action::RailCommands: RailCommands category router
//!
//! ## Contract
//!
//! - Declares the `RailCommands` children of `Console::Dispatch::Action`:
//!   `Rail`, `Rails`, `Select`, `Emulate`, `Machines`; each is read from
//!   `Action/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Rail.rs"]
pub mod Rail;

#[path = "Rails.rs"]
pub mod Rails;

#[path = "Select.rs"]
pub mod Select;

#[path = "Emulate.rs"]
pub mod Emulate;

#[path = "Machines.rs"]
pub mod Machines;
