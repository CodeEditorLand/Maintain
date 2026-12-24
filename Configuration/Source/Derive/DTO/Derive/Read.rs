//! # Derive::DTO::Derive::Read: the DTO manifest readers
//!
//! ## Contract
//!
//! - `Schema index`: declares `Collect_Imports`, `Expand_Flatten`, `Read_Classification`, `Read_Families`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Collect_Imports;

pub mod Expand_Flatten;

pub mod Read_Classification;

pub mod Read_Families;
