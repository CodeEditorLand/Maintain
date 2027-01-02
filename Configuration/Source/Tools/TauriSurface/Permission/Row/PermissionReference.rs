//! # Tools::TauriSurface::Permission::Row::PermissionReference: one vendored permission reference document.
//!
//! ## Contract
//!
//! - `Struct`: One vendored permission reference document.
//! - `Fn`: validates one row body (wired through
//!   `Common::Define_Notice_Kind!`).
//! - `Type`: the canonical `PermissionReferenceKind` Container row;
//!   `As_Container` wraps the body.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// One vendored permission reference document.
#[derive(
	Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	/// The permission namespace.
	pub Namespace: String,

	/// Every valid identifier in the namespace, including
	/// `<namespace>:default`.
	pub Identifiers: BBTreeSet<String>,

	/// Identifiers included by the namespace's `default` permission set.
	pub DefaultIncludes: Vec<String>,
}

/// Validates one PermissionReference row: Namespace is required.
pub fn Fn(Body: &Struct) -> Result<(), String> {
	if Body.Namespace.trim().is_empty() {
		return Err(String::from(
			"ConfigurationPermissionReference: Namespace is required",
		));
	}

	Ok(())
}

// Canonical ConfigurationPermissionReference Container kind (`Body =
// PermissionReference`).
Common::Define_Notice_Kind!(
	PermissionReferenceKind,
	"ConfigurationPermissionReference",
	Struct,
	Columns = ["Namespace", "Identifiers", "DefaultIncludes"],
	Validate = Fn
);

/// Canonical Container row for one PermissionReference.
pub type Type = Common::Notice::Row<PermissionReferenceKind>;

impl Struct {
	/// Wraps this PermissionReference row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(
			format!("ConfigurationPermissionReference:{}", self.Namespace),
			self.clone(),
		)
	}
}

use bbtree::unsync::BBTreeSet;
