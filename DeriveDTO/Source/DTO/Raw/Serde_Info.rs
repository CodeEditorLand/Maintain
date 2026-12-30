//! # DeriveDTO::DTO::Raw::Serde_Info: The serde attributes of one item, field or variant.
//!
//! ## Contract
//!
//! - `Struct`: The serde attributes of one item, field or variant.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Raw`; the parent module owns the shared
//!   contract.

/// The serde attributes of one item, field or variant.
#[derive(Debug, Clone, Default)]
pub struct Struct {
	pub Rename:Option<String>,

	pub Rename_All:Option<String>,

	/// Every `#[serde(alias = "...")]` accepted on deserialisation, in
	/// declaration order. Aliases are not emitted as TypeScript members, but
	/// the contract validator rejects an alias that collides with another
	/// field or variant name.
	pub Aliases:Vec<String>,

	pub Skip:bool,

	pub Skip_Serializing:bool,

	pub Skip_Serializing_If:Option<String>,

	pub Flatten:bool,

	pub Transparent:bool,

	pub Tagged:bool,
}
