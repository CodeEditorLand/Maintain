//! # Tools::TauriSurface::Descriptor::CapabilityPolicy: one capability policy row from `TauriSecurity.json`.
//!
//! ## Contract
//!
//! - `Struct`: One capability policy row from `TauriSecurity.json`.
//! - `Type`: the canonical `CapabilityPolicyKind` Container row; `As_Container`
//!   wraps the body.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// One capability policy row from `TauriSecurity.json`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// The `$schema` value copied into the generated capability.
	#[serde(default, rename = "schema")]
	pub Schema: Option<String>,

	/// Window label patterns.
	#[serde(default, rename = "windows")]
	pub Windows: Vec<String>,

	/// Remote URL policy.
	#[serde(default, rename = "remote")]
	pub Remote: Option<RemotePolicy>,

	/// App-level permission identifiers granted in addition to derived ones.
	#[serde(default, rename = "appPermissions")]
	pub App_Permissions: Vec<String>,
}

// Canonical ConfigurationCapabilityPolicy Container kind (`Body =
// CapabilityPolicy`).
Common::Define_Notice_Kind!(
	CapabilityPolicyKind,
	"ConfigurationCapabilityPolicy",
	Struct,
	Columns = ["Schema", "Windows", "Remote", "App_Permissions"]
);

/// Canonical Container row for one CapabilityPolicy.
pub type Type = Common::Notice::Row<CapabilityPolicyKind>;

impl Struct {
	/// Wraps this CapabilityPolicy row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(
			String::from("ConfigurationCapabilityPolicy"),
			self.clone(),
		)
	}
}

use crate::Tools::TauriSurface::Descriptor::RemotePolicy::Struct as RemotePolicy;
