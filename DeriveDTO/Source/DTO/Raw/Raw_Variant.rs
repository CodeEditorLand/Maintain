//! # DeriveDTO::DTO::Raw::Raw_Variant: One parsed variant before type resolution.
//!
//! ## Contract
//!
//! - `Struct`: One parsed variant before type resolution.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Raw`; the parent module owns the shared
//!   contract.

/// One parsed variant before type resolution.
#[derive(Debug, Clone)]
pub struct Struct {
	pub Name:String,

	pub Wire_Name:String,

	pub Aliases:Vec<String>,

	pub Payload:Option<Raw_Type>,
}

use crate::DTO::Raw::Raw_Type::Enum as Raw_Type;
