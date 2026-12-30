//! # DeriveDTO::DTO::Derive::Read: the DTO manifest readers
//!
//! ## Contract
//!
//! - `Schema index`: declares `Collect_Imports`, `Expand_Flatten`,
//!   `Read_Classification`, `Read_Families`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Read/Collect_Imports.rs"]
pub mod Collect_Imports;

#[path = "Read/Expand_Flatten.rs"]
pub mod Expand_Flatten;

#[path = "Read/Read_Classification.rs"]
pub mod Read_Classification;

#[path = "Read/Read_Families.rs"]
pub mod Read_Families;
