//! # Derive::DTO::Raw: the raw Rust declaration records
//!
//! ## Contract
//!
//! - `Schema index`: declares `Raw_Family`, `Raw_Field`, `Raw_Item`, `Raw_Type`, `Raw_Variant`, `Serde_Info`, `Wire_Pair`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Raw_Family;

pub mod Raw_Field;

pub mod Raw_Item;

pub mod Raw_Type;

pub mod Raw_Variant;

pub mod Serde_Info;

pub mod Wire_Pair;
