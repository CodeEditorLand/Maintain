//! # Test::Knowledge::Sync::Handler: Handler cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Handler_ArrT_Exports`, `Handler_Rows`,
//!   `Handler_Vocabulary_Wires`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Handler/Handler_ArrT_Exports.rs"]
pub mod Handler_ArrT_Exports;

#[path = "Handler/Handler_Rows.rs"]
pub mod Handler_Rows;

#[path = "Handler/Handler_Vocabulary_Wires.rs"]
pub mod Handler_Vocabulary_Wires;
