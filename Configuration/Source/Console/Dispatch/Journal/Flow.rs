//! # Console::Dispatch::Journal::Flow: Flow category router
//!
//! ## Contract
//!
//! - Declares the `Flow` children of `Console::Dispatch::Journal`:
//!   `Requirement`, `Rounds`, `Explore`, `Dispatch`, `Watch`; each is read from
//!   `Journal/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Requirement.rs"]
pub mod Requirement;

#[path = "Rounds.rs"]
pub mod Rounds;

#[path = "Explore.rs"]
pub mod Explore;

#[path = "Dispatch.rs"]
pub mod Dispatch;

#[path = "Watch.rs"]
pub mod Watch;
