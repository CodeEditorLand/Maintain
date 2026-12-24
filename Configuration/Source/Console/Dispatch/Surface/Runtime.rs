//! # Console::Dispatch::Surface::Runtime: Runtime category router
//!
//! ## Contract
//!
//! - Declares the `Runtime` children of `Console::Dispatch::Surface`:
//!   `Exits`, `Terminal`, `Errors`, `IPC`, `Env`; each is read from
//!   `Surface/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Exits.rs"]
pub mod Exits;

#[path = "Terminal.rs"]
pub mod Terminal;

#[path = "Errors.rs"]
pub mod Errors;

#[path = "IPC.rs"]
pub mod IPC;

#[path = "Env.rs"]
pub mod Env;
