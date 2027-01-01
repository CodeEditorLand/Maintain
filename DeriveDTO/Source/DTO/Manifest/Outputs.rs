//! # DeriveDTO::DTO::Manifest::Outputs: The generated output paths of one family.
//!
//! ## Contract
//!
//! - `ManifestOutputs`: The generated output paths of one family.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Manifest`; the parent module owns the shared
//!   contract.

/// The generated output paths of one family.
#[derive(Debug, Clone, Copy)]
pub struct ManifestOutputs {
	/// Sky TypeScript declaration path.
	pub Sky: &'static str,

	/// Mountain Rust module path.
	pub Mountain: &'static str,
}

/// Validates one ManifestOutputs row: Sky is required.
pub fn Validate_ManifestOutputs(Body: &ManifestOutputs) -> Result<(), String> {
	if Body.Sky.trim().is_empty() {
		return Err(String::from("DeriveDTOManifestOutputs: Sky is required"));
	}

	Ok(())
}

// Canonical DeriveDTOManifestOutputs Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ManifestOutputsKind,
	"DeriveDTOManifestOutputs",
	ManifestOutputs,
	Columns = ["Sky", "Mountain"],
	Validate = Validate_ManifestOutputs
);

/// Canonical Container row for one ManifestOutputs.
pub type ManifestOutputsContainer = Carrier::Row<ManifestOutputsKind>;

impl ManifestOutputs {
	/// Wraps this ManifestOutputs row as one canonical Container row.
	pub fn As_Container(&self) -> ManifestOutputsContainer {
		ManifestOutputsContainer::From_Body(
			format!("DeriveDTOManifestOutputs:{}", self.Sky),
			self.clone(),
		)
	}
}
