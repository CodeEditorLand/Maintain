//! # Console::Dispatch::Action: Action category router
//!
//! ## Contract
//!
//! - Declares the `Action` categories `RailCommands` (rail, rails, select,
//!   emulate and machines command arms), `Workflow` (advance, propose, claim,
//!   review, admit/refuse/retire, code and unknown arms); each category router
//!   declares its children from `Action/<Child>.rs`.
//! - Public re-export contract: `pub use RailCommands::*;`, `pub use
//!   Workflow::*;` preserve every old path `Action::<Child>`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

pub mod RailCommands;

pub mod Workflow;

pub use RailCommands::*;

pub use Workflow::*;
