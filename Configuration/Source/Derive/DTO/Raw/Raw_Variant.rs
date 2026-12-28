//! # Derive::DTO::Raw::Raw_Variant: One parsed variant before type resolution.
//!
//! ## Contract
//!
//! - `Struct`: One parsed variant before type resolution.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Raw`; the parent module owns the shared
//!   contract.

/// One parsed variant before type resolution.
#[derive(Debug, Clone)]
pub(crate) struct Struct {

	pub(crate) Name:String,

	pub(crate) Wire_Name:String,

	pub(crate) Aliases:Vec<String>,

	pub(crate) Payload:Option<Raw_Type>,
}

use crate::Derive::DTO::Raw::Raw_Type::Enum as Raw_Type;
