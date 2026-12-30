//! # DeriveDTO::DTO::Resolve: the DTO type resolution helpers
//!
//! ## Contract
//!
//! - `Schema index`: declares `Find_Manifest_Item`, `Raw_Type_Of`,
//!   `Resolve_Item`, `Resolve_Type`, `Unwrap_Option`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Resolve/Find_Manifest_Item.rs"]
pub mod Find_Manifest_Item;

#[path = "Resolve/Raw_Type_Of.rs"]
pub mod Raw_Type_Of;

#[path = "Resolve/Resolve_Item.rs"]
pub mod Resolve_Item;

#[path = "Resolve/Resolve_Type.rs"]
pub mod Resolve_Type;

#[path = "Resolve/Unwrap_Option.rs"]
pub mod Unwrap_Option;
