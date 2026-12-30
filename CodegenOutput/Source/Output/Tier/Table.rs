//! # CodegenOutput::Output::Tier::Table: the one tier capability table and mirror list
//!
//! ## Contract
//!
//! - `Schema index`: declares `Capability`, `Capabilities` and `Mirrors`; owns
//!   no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Table` declares the tier capability table.

pub mod Capabilities;

pub mod Capability;

pub mod Mirrors;
