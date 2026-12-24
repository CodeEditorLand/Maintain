//! # Derive::DTO::Parse: the DTO source parsing helpers
//!
//! ## Contract
//!
//! - `Schema index`: declares `Flatten_Use_Tree`, `Is_Test`, `Macro_Wire_Variants`, `Normalize_Use`, `Parse_File`, `Parse_Families`, `Parse_Serde`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Flatten_Use_Tree;

pub mod Is_Test;

pub mod Macro_Wire_Variants;

pub mod Normalize_Use;

pub mod Parse_File;

pub mod Parse_Families;

pub mod Parse_Serde;
