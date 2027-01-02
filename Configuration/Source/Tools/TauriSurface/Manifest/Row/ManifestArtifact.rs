//! # Tools::TauriSurface::Manifest::Row::ManifestArtifact: one generated artefact's digest in a `Manifest::Row::SurfaceManifest::Struct`.
//!
//! ## Contract
//!
//! - `Struct`: One generated artefact's digest in a
//!   `Manifest::Row::SurfaceManifest::Struct`.
//! - `Fn`: validates one row body (wired through
//!   `Common::Define_Notice_Kind!`).
//! - `Type`: the canonical `ManifestArtifactKind` Container row; `As_Container`
//!   wraps the body.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// One generated artefact's digest in a `Manifest::Row::SurfaceManifest::Struct`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Repo-relative artefact path.
	pub Path: String,

	/// Lower-case hex SHA-256 of the rendered bytes.
	pub SHA256: String,

	/// Rendered byte length.
	pub Bytes: usize,
}

/// Validates one ManifestArtifact row: Path is required.
pub fn Fn(Body: &Struct) -> Result<(), String> {
	if Body.Path.trim().is_empty() {
		return Err(String::from(
			"ConfigurationManifestArtifact: Path is required",
		));
	}

	Ok(())
}

// Canonical ConfigurationManifestArtifact Container kind (`Body =
// ManifestArtifact`).
Common::Define_Notice_Kind!(
	ManifestArtifactKind,
	"ConfigurationManifestArtifact",
	Struct,
	Columns = ["Path", "SHA256", "Bytes"],
	Validate = Fn
);

/// Canonical Container row for one ManifestArtifact.
pub type Type = Common::Notice::Row<ManifestArtifactKind>;

impl Struct {
	/// Wraps this ManifestArtifact row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(
			format!("ConfigurationManifestArtifact:{}", self.Path),
			self.clone(),
		)
	}
}
