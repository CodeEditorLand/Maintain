//! # Console::Dispatch::Schema::Contributions: Contributions category router
//!
//! ## Contract
//!
//! - Declares the `Contributions` children of `Console::Dispatch::Schema`:
//!   `Keybindings`, `Menus`, `Uses`, `Needs`, `Aliases`; each is read from
//!   `Schema/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Keybindings.rs"]
pub mod Keybindings;

#[path = "Menus.rs"]
pub mod Menus;

#[path = "Uses.rs"]
pub mod Uses;

#[path = "Needs.rs"]
pub mod Needs;

#[path = "Aliases.rs"]
pub mod Aliases;
