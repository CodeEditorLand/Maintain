//! # DeriveDTO::DTO::Manifest::Family_Manifest: The typed Common family manifest.
//!
//! ## Contract
//!
//! - `ManifestFamily_Manifest`: The Common family manifest built from the typed
//!   family table.
//! - `Schema`: The manifest schema version.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Manifest`; the parent module owns the shared
//!   contract.

/// The manifest schema version.
pub const Schema: u32 = 1;

/// The Common family manifest.
#[derive(Debug, Clone)]
pub struct ManifestFamily_Manifest {
	/// Manifest schema version.
	pub Schema: u32,

	/// Declared DTO families.
	pub Families: Vec<Family>,
}

// Canonical DeriveDTOManifestFamily_Manifest Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ManifestFamily_ManifestKind,
	"DeriveDTOManifestFamily_Manifest",
	ManifestFamily_Manifest,
	Columns = ["Schema", "Families"]
);

/// Canonical Container row for one ManifestFamily_Manifest.
pub type ManifestFamily_ManifestContainer =
	Carrier::Row<ManifestFamily_ManifestKind>;

impl ManifestFamily_Manifest {
	/// Wraps this ManifestFamily_Manifest row as one canonical Container row.
	pub fn As_Container(&self) -> ManifestFamily_ManifestContainer {
		ManifestFamily_ManifestContainer::From_Body(
			format!("DeriveDTOManifestFamily_Manifest:{}", self.Schema),
			self.clone(),
		)
	}
}

use crate::DTO::Manifest::Family::ManifestFamilyRow as Family;
