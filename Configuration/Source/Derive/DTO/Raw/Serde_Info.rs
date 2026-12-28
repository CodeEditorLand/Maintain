//! # Derive::DTO::Raw::Serde_Info: The serde attributes of one item, field or variant.
//!
//! ## Contract
//!
//! - `Struct`: The serde attributes of one item, field or variant.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Raw`; the parent module owns the shared
//!   contract.

/// The serde attributes of one item, field or variant.
#[derive(Debug, Clone, Default)]
pub(crate) struct Struct {

	pub(crate) Rename:Option<String>,

	pub(crate) Rename_All:Option<String>,

	/// Every `#[serde(alias = "...")]` accepted on deserialisation, in
	/// declaration order. Aliases are not emitted as TypeScript members, but
	/// the contract validator rejects an alias that collides with another
	/// field or variant name.
	pub(crate) Aliases:Vec<String>,

	pub(crate) Skip:bool,

	pub(crate) Skip_Serializing:bool,

	pub(crate) Skip_Serializing_If:Option<String>,

	pub(crate) Flatten:bool,

	pub(crate) Transparent:bool,

	pub(crate) Tagged:bool,
}
