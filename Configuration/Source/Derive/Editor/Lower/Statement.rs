//! # Derive::Editor::Lower::Statement: the statement lowering
//!
//! ## Contract
//!
//! - `Schema index`: declares `Assign`, `Block`, `Conditional`, `For_`, `One`, `Update_`, `Value_`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Assign;

pub mod Block;

pub mod Conditional;

pub mod For_;

pub mod One;

pub mod Update_;

pub mod Value_;
