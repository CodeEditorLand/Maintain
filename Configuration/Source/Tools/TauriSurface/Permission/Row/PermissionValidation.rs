//! # Tools::TauriSurface::Permission::Row::PermissionValidation: the outcome of validating one capability permission list.
//!
//! ## Contract
//!
//! - `Struct`: The outcome of validating one capability permission list.
//! - `Type`: the canonical `PermissionValidationKind` Container row;
//!   `As_Container` wraps the body.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// The outcome of validating one capability permission list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Struct {
	/// Hard errors.
	pub Errors: Vec<String>,

	/// Grants already implied by a listed aggregate.
	pub Redundant: Vec<RedundantGrant>,
}

// Canonical ConfigurationPermissionValidation Container kind (`Body =
// PermissionValidation`).
Common::Define_Notice_Kind!(
	PermissionValidationKind,
	"ConfigurationPermissionValidation",
	Struct,
	Columns = ["Errors", "Redundant"]
);

/// Canonical Container row for one PermissionValidation.
pub type Type = Common::Notice::Row<PermissionValidationKind>;

impl Struct {
	/// Wraps this PermissionValidation row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(
			String::from("ConfigurationPermissionValidation"),
			self.clone(),
		)
	}
}

use crate::Tools::TauriSurface::Permission::Row::RedundantGrant::Struct as RedundantGrant;
