//! # Console::Dispatch::Row::SessionRows: SessionRows category router
//!
//! ## Contract
//!
//! - Declares the `SessionRows` children of `Console::Dispatch::Row`:
//!   `Sessions`, `Session`, `Turns`, `Reference`; each is read from
//!   `Row/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Sessions.rs"]
pub mod Sessions;

#[path = "Session.rs"]
pub mod Session;

#[path = "Turns.rs"]
pub mod Turns;

#[path = "Reference.rs"]
pub mod Reference;
