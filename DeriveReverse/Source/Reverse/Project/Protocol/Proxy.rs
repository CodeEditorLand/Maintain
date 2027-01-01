//! # DeriveReverse::Reverse::Project::Protocol::Proxy: one selected `ExtHost*` proxy row
//!
//! ## Contract
//!
//! - `ProtocolProxy`: one `ExtHost*` proxy row with its `ID` and shape
//!   `Interface`.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Project::Protocol`; the parent module
//!   owns the shared contract.

/// One selected `ExtHost*` proxy row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtocolProxy {
	/// The proxy name (`createProxyIdentifier('ExtHostX')`).
	pub ID: String,

	/// The shape interface named in the type argument.
	pub Interface: String,
}

/// Validates one ProtocolProxy row: ID is required.
pub fn Validate_ProtocolProxy(Body: &ProtocolProxy) -> Result<(), String> {
	if Body.ID.trim().is_empty() {
		return Err(String::from("DeriveReverseProtocolProxy: ID is required"));
	}

	Ok(())
}

// Canonical DeriveReverseProtocolProxy Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProtocolProxyKind,
	"DeriveReverseProtocolProxy",
	ProtocolProxy,
	Columns = ["ID", "Interface"],
	Validate = Validate_ProtocolProxy
);

/// Canonical Container row for one ProtocolProxy.
pub type ProtocolProxyContainer = Carrier::Row<ProtocolProxyKind>;

impl ProtocolProxy {
	/// Wraps this ProtocolProxy row as one canonical Container row.
	pub fn As_Container(&self) -> ProtocolProxyContainer {
		ProtocolProxyContainer::From_Body(
			format!("DeriveReverseProtocolProxy:{}", self.ID),
			self.clone(),
		)
	}
}
