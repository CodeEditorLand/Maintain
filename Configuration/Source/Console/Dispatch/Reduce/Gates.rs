//! # Console::Dispatch::Reduce::Gates: Gates category router
//!
//! ## Contract
//!
//! - Declares the `Gates` children of `Console::Dispatch::Reduce`: `Cascade`,
//!   `Check`, `Gate`, `Derive`; each is read from `Reduce/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Cascade.rs"]
pub mod Cascade;

#[path = "Check.rs"]
pub mod Check;

#[path = "Gate.rs"]
pub mod Gate;

#[path = "Derive.rs"]
pub mod Derive;
