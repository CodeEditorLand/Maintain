//! # Tools::TauriSurface::Descriptor::RemotePolicy: the remote URL pattern list of one capability policy.
//!
//! ## Contract
//!
//! - `Struct`: The remote URL pattern list of one capability policy.
//! - `Type`: the canonical `RemotePolicyKind` Container row; `As_Container`
//!   wraps the body.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// The remote URL pattern list of one capability policy.
#[derive(
	Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	/// Loopback URL patterns.
	#[serde(default, rename = "urls")]
	pub URLs: Vec<String>,
}

// Canonical ConfigurationRemotePolicy Container kind (`Body = Struct`).
Common::Define_Notice_Kind!(
	RemotePolicyKind,
	"ConfigurationRemotePolicy",
	Struct,
	Columns = ["URLs"]
);

/// Canonical Container row for one RemotePolicy.
pub type Type = Common::Notice::Row<RemotePolicyKind>;

impl Struct {
	/// Wraps this RemotePolicy row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(String::from("ConfigurationRemotePolicy"), self.clone())
	}
}
