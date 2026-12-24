//! # Derive::DTO::Raw::Serde_Info: The serde attributes of one item, field or variant.
//!
//! ## Contract
//!
//! - `Struct`: The serde attributes of one item, field or variant.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Raw`; the parent module owns the shared contract.

/// The serde attributes of one item, field or variant.
#[derive(Debug, Clone, Default)]
pub(crate) struct Struct {
	Rename:Option<String>,

	Rename_All:Option<String>,

	Skip:bool,

	Skip_Serializing:bool,

	Skip_Serializing_If:Option<String>,

	Flatten:bool,

	Transparent:bool,

	Tagged:bool,
}
