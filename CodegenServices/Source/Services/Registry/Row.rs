//! # CodegenServices::Services::Registry::Row: one typed service registry row
//!
//! ## Contract
//!
//! - `RegistryRowRow`: one `__CEL_SERVICES__` bag key, its generated Rust
//!   identifier and the Rest fact identity behind it (empty strings for an
//!   authored key).

/// One typed service registry row.
#[derive(Debug, Clone)]
pub struct RegistryRowRow {
	/// The exact `__CEL_SERVICES__` bag key.
	pub Key: String,

	/// The generated Rust enum variant name.
	pub Identifier: String,

	/// The Rest `services` fact ID, or an empty string for an authored key.
	pub ServiceID: String,

	/// The upstream service symbol, or an empty string for an authored key.
	pub Symbol: String,

	/// The tree-relative module declaring the service, or an empty string.
	pub Module: String,
}

/// Validates one RegistryRowRow row: Key is required.
pub fn Validate_RegistryRowRow(Body: &RegistryRowRow) -> Result<(), String> {
	if Body.Key.trim().is_empty() {
		return Err(String::from(
			"CodegenServicesRegistryRowRow: Key is required",
		));
	}

	Ok(())
}

// Canonical CodegenServicesRegistryRowRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RegistryRowRowKind,
	"CodegenServicesRegistryRowRow",
	RegistryRowRow,
	Columns = ["Key", "Identifier", "ServiceID", "Symbol", "Module"],
	Validate = Validate_RegistryRowRow
);

/// Canonical Container row for one RegistryRowRow.
pub type RegistryRowRowContainer = Carrier::Row<RegistryRowRowKind>;

impl RegistryRowRow {
	/// Wraps this RegistryRowRow row as one canonical Container row.
	pub fn As_Container(&self) -> RegistryRowRowContainer {
		RegistryRowRowContainer::From_Body(
			format!("CodegenServicesRegistryRowRow:{}", self.Key),
			self.clone(),
		)
	}
}
