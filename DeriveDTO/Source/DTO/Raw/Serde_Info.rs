//! # DeriveDTO::DTO::Raw::Serde_Info: The serde attributes of one item, field or variant.
//!
//! ## Contract
//!
//! - `RawSerde_Info`: The serde attributes of one item, field or variant.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Raw`; the parent module owns the shared
//!   contract.

/// The serde attributes of one item, field or variant.
#[derive(Debug, Clone, Default)]
pub struct RawSerde_Info {
	pub Rename: Option<String>,

	pub Rename_All: Option<String>,

	/// Every `#[serde(alias = "...")]` accepted on deserialisation, in
	/// declaration order. Aliases are not emitted as TypeScript members, but
	/// the contract validator rejects an alias that collides with another
	/// field or variant name.
	pub Aliases: Vec<String>,

	pub Skip: bool,

	pub Skip_Serializing: bool,

	pub Skip_Serializing_If: Option<String>,

	pub Flatten: bool,

	pub Transparent: bool,

	pub Tagged: bool,
}

// Canonical DeriveDTORawSerde_Info Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RawSerde_InfoKind,
	"DeriveDTORawSerde_Info",
	RawSerde_Info,
	Columns = [
		"Rename",
		"Rename_All",
		"Aliases",
		"Skip",
		"Skip_Serializing",
		"Skip_Serializing_If",
		"Flatten",
		"Transparent",
		"Tagged"
	]
);

/// Canonical Container row for one RawSerde_Info.
pub type RawSerde_InfoContainer = Carrier::Row<RawSerde_InfoKind>;

impl RawSerde_Info {
	/// Wraps this RawSerde_Info row as one canonical Container row.
	pub fn As_Container(&self) -> RawSerde_InfoContainer {
		RawSerde_InfoContainer::From_Body(
			format!("DeriveDTORawSerde_Info:{}", self.Skip),
			self.clone(),
		)
	}
}
