//! # Console::Dispatch::Key::Analysis: Analysis category router
//!
//! ## Contract
//!
//! - Declares the `Analysis` children of `Console::Dispatch::Key`: `Replay`,
//!   `Replayturns`, `Diff`, `Diagnostics`, `Checks`; each is read from
//!   `Key/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Replay.rs"]
pub mod Replay;

#[path = "Replayturns.rs"]
pub mod Replayturns;

#[path = "Diff.rs"]
pub mod Diff;

#[path = "Diagnostics.rs"]
pub mod Diagnostics;

#[path = "Checks.rs"]
pub mod Checks;
