//! # Tools::TauriSurface::Surface::Capability: one generated capability document.
//!
//! ## Contract
//!
//! - `Struct`: One generated capability document.
//! - `Fn`: validates one row body (wired through
//!   `Common::Define_Notice_Kind!`).
//! - `Type`: the canonical `CapabilityKind` Container row; `As_Container` wraps
//!   the body.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// One generated capability document.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Struct {
	/// The schema reference, omitted when the descriptor omits it.
	#[serde(rename = "$schema", skip_serializing_if = "Option::is_none")]
	pub Schema: Option<String>,

	/// The capability identifier.
	#[serde(rename = "identifier")]
	pub Identifier: String,

	/// Window label patterns.
	#[serde(rename = "windows")]
	pub Windows: Vec<String>,

	/// Remote URL policy, omitted when the descriptor omits it.
	#[serde(rename = "remote", skip_serializing_if = "Option::is_none")]
	pub Remote: Option<RemotePolicy>,

	/// Sorted unique permission identifiers.
	#[serde(rename = "permissions")]
	pub Permissions: Vec<String>,
}

/// Validates one Capability row: Identifier is required.
pub fn Fn(Body: &Struct) -> Result<(), String> {
	if Body.Identifier.trim().is_empty() {
		return Err(String::from(
			"ConfigurationCapability: Identifier is required",
		));
	}

	Ok(())
}

// Canonical ConfigurationCapability Container kind (`Body = Struct`).
Common::Define_Notice_Kind!(
	CapabilityKind,
	"ConfigurationCapability",
	Struct,
	Columns = ["Schema", "Identifier", "Windows", "Remote", "Permissions"],
	Validate = Fn
);

/// Canonical Container row for one Capability.
pub type Type = Common::Notice::Row<CapabilityKind>;

impl Struct {
	/// Wraps this Capability row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(
			format!("ConfigurationCapability:{}", self.Identifier),
			self.clone(),
		)
	}
}

use crate::Tools::TauriSurface::Descriptor::RemotePolicy::Struct as RemotePolicy;
