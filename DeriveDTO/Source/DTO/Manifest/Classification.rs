//! # DeriveDTO::DTO::Manifest::Classification: The typed Mountain classification manifest.
//!
//! ## Contract
//!
//! - `ManifestClassification`: The Mountain classification manifest built from
//!   the typed classification tables.
//! - `Schema`: The manifest schema version.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Manifest`; the parent module owns the shared
//!   contract.

/// The manifest schema version.
pub const Schema: u32 = 1;

/// The Mountain classification manifest.
#[derive(Debug, Clone)]
pub struct ManifestClassification {
	/// Manifest schema version.
	pub Schema: u32,

	/// Wire types mapped to a Common DTO.
	pub Mapped: Vec<Mapped>,

	/// Wire types that still need a Common DTO.
	pub Pending: Vec<Pending>,

	/// Internal state/config serde types that stay authored.
	pub Allow: Vec<Allow>,
}

// Canonical DeriveDTOManifestClassification Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ManifestClassificationKind,
	"DeriveDTOManifestClassification",
	ManifestClassification,
	Columns = ["Schema", "Mapped", "Pending", "Allow"]
);

/// Canonical Container row for one ManifestClassification.
pub type ManifestClassificationContainer =
	Carrier::Row<ManifestClassificationKind>;

impl ManifestClassification {
	/// Wraps this ManifestClassification row as one canonical Container row.
	pub fn As_Container(&self) -> ManifestClassificationContainer {
		ManifestClassificationContainer::From_Body(
			format!("DeriveDTOManifestClassification:{}", self.Schema),
			self.clone(),
		)
	}
}

use crate::DTO::Manifest::{
	Allow::ManifestAllow as Allow,
	Mapped::ManifestMapped as Mapped,
	Pending::ManifestPending as Pending,
};
