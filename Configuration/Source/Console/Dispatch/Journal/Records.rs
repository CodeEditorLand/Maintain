//! # Console::Dispatch::Journal::Records: Records category router
//!
//! ## Contract
//!
//! - Declares the `Records` children of `Console::Dispatch::Journal`:
//!   `Statefamilies`, `Events`, `Plans`, `Changes`, `Receipts`; each is read
//!   from `Journal/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Statefamilies.rs"]
pub mod Statefamilies;

#[path = "Events.rs"]
pub mod Events;

#[path = "Plans.rs"]
pub mod Plans;

#[path = "Changes.rs"]
pub mod Changes;

#[path = "Receipts.rs"]
pub mod Receipts;
