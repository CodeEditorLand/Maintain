//! # DeriveDTO::DTO::Raw: the raw Rust declaration records
//!
//! ## Contract
//!
//! - `Schema index`: declares `Raw_Family`, `Raw_Field`, `Raw_Item`,
//!   `Raw_Type`, `Raw_Variant`, `Serde_Info`, `Wire_Pair`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Raw/Raw_Family.rs"]
pub mod Raw_Family;

#[path = "Raw/Raw_Field.rs"]
pub mod Raw_Field;

#[path = "Raw/Raw_Item.rs"]
pub mod Raw_Item;

#[path = "Raw/Raw_Type.rs"]
pub mod Raw_Type;

#[path = "Raw/Raw_Variant.rs"]
pub mod Raw_Variant;

#[path = "Raw/Serde_Info.rs"]
pub mod Serde_Info;

#[path = "Raw/Wire_Pair.rs"]
pub mod Wire_Pair;
