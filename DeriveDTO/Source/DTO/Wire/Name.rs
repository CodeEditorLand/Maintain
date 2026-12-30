//! # DeriveDTO::DTO::Wire::Name: the DTO field and variant name rules
//!
//! ## Contract
//!
//! - `Schema index`: declares `Lower_First`, `Pascal_Field`, `Snake_Variant`,
//!   `Wire_Field`, `Wire_Variant`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Name/Lower_First.rs"]
pub mod Lower_First;

#[path = "Name/Pascal_Field.rs"]
pub mod Pascal_Field;

#[path = "Name/Snake_Variant.rs"]
pub mod Snake_Variant;

#[path = "Name/Wire_Field.rs"]
pub mod Wire_Field;

#[path = "Name/Wire_Variant.rs"]
pub mod Wire_Variant;
