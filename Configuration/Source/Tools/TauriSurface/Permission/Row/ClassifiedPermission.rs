//! # Tools::TauriSurface::Permission::Row::ClassifiedPermission: the result of classifying one permission identifier.
//!
//! ## Contract
//!
//! - `Struct`: The result of classifying one permission identifier.
//! - `Fn`: validates one row body (wired through
//!   `Common::Define_Notice_Kind!`).
//! - `Type`: the canonical `ClassifiedPermissionKind` Container row;
//!   `As_Container` wraps the body.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// The result of classifying one permission identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// `core:<plugin>`, `<plugin>` or `None` for an app permission.
	pub Namespace: Option<String>,

	/// The local name after the namespace.
	pub Local: String,

	/// Whether the namespace is a core plugin (`core:<plugin>`).
	pub Core: bool,
}

/// Validates one ClassifiedPermission row: Local is required.
pub fn Fn(Body: &Struct) -> Result<(), String> {
	if Body.Local.trim().is_empty() {
		return Err(String::from(
			"ConfigurationClassifiedPermission: Local is required",
		));
	}

	Ok(())
}

// Canonical ConfigurationClassifiedPermission Container kind (`Body =
// ClassifiedPermission`).
Common::Define_Notice_Kind!(
	ClassifiedPermissionKind,
	"ConfigurationClassifiedPermission",
	Struct,
	Columns = ["Namespace", "Local", "Core"],
	Validate = Fn
);

/// Canonical Container row for one ClassifiedPermission.
pub type Type = Common::Notice::Row<ClassifiedPermissionKind>;

impl Struct {
	/// Wraps this ClassifiedPermission row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(
			format!("ConfigurationClassifiedPermission:{}", self.Local),
			self.clone(),
		)
	}
}
