//! # Derive::DTO::Wire::Name: the DTO field and variant name rules
//!
//! ## Contract
//!
//! - `Schema index`: declares `Lower_First`, `Pascal_Field`, `Snake_Variant`, `Wire_Field`, `Wire_Variant`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Lower_First;

pub mod Pascal_Field;

pub mod Snake_Variant;

pub mod Wire_Field;

pub mod Wire_Variant;
