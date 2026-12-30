//! # DeriveDTO::DTO::Parse: the DTO source parsing helpers
//!
//! ## Contract
//!
//! - `Schema index`: declares `Flatten_Use_Tree`, `Is_Test`,
//!   `Macro_Wire_Variants`, `Normalize_Use`, `Parse_File`, `Parse_Families`,
//!   `Parse_Serde`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Parse/Flatten_Use_Tree.rs"]
pub mod Flatten_Use_Tree;

#[path = "Parse/Is_Test.rs"]
pub mod Is_Test;

#[path = "Parse/Macro_Wire_Variants.rs"]
pub mod Macro_Wire_Variants;

#[path = "Parse/Normalize_Use.rs"]
pub mod Normalize_Use;

#[path = "Parse/Parse_File.rs"]
pub mod Parse_File;

#[path = "Parse/Parse_Families.rs"]
pub mod Parse_Families;

#[path = "Parse/Parse_Serde.rs"]
pub mod Parse_Serde;
