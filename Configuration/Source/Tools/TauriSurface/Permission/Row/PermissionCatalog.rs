//! # Tools::TauriSurface::Permission::Row::PermissionCatalog: the vendored core/plugin references plus Mountain's app permissions.
//!
//! ## Contract
//!
//! - `Struct`: The vendored core/plugin references plus Mountain's app permissions.
//! - `Type`: the canonical `PermissionCatalogKind` Container row; `As_Container` wraps the body.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared contract.

/// The vendored core/plugin references plus Mountain's app permissions.
#[derive(Debug, Clone, Default)]
pub struct Struct {
	/// Namespace -> reference.
	pub Namespaces: BBTreeMap<String, PermissionReference>,

	/// App-level permission identifiers (bare names).
	pub App: BBTreeSet<String>,
}

// Canonical ConfigurationPermissionCatalog Container kind (`Body =
// PermissionCatalog`).
Common::Define_Notice_Kind!(
	PermissionCatalogKind,
	"ConfigurationPermissionCatalog",
	Struct,
	Columns = ["Namespaces", "App"]
);

/// Canonical Container row for one PermissionCatalog.
pub type Type =
	Common::Notice::Row<PermissionCatalogKind>;

impl Struct {
	/// Wraps this PermissionCatalog row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(
			String::from("ConfigurationPermissionCatalog"),
			self.clone(),
		)
	}
}

use bbtree::unsync::BBTreeMap;
use bbtree::unsync::BBTreeSet;

use crate::Tools::TauriSurface::Permission::Row::PermissionReference::Struct as PermissionReference;
