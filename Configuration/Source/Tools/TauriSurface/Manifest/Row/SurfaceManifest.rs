//! # Tools::TauriSurface::Manifest::Row::SurfaceManifest: A typed, serialisable manifest of Mountain's derived Tauri surface.
//!
//! ## Contract
//!
//! - `Struct`: A typed, serialisable manifest of Mountain's derived Tauri surface.
//! - `Fn`: validates one row body (wired through `Common::Define_Notice_Kind!`).
//! - `Type`: the canonical `SurfaceManifestKind` Container row; `As_Container` wraps the body.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared contract.

/// A typed, serialisable manifest of Mountain's derived Tauri surface.
///
/// Reusable by Mountain's build, the shared Deriver and gates: it records the
/// facts derived from the parsed handler registrations, capability descriptor,
/// authored webview sources, CSP and MIME table, plus the SHA-256 of every
/// artefact the generator would write. A build can compare its own derivation
/// with this manifest without reading generated projections. It is carried in
/// memory and embedded in the canonical certificate's `Metadata.Surface`; no
/// `Manifest.json` file is emitted. The one provenance *certificate* shape is
/// `Hosted::Derivation::Certificate`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Manifest schema identifier.
	pub Schema: String,

	/// The descriptor path the facts were derived from.
	pub Descriptor: String,

	/// Number of registered handlers.
	pub RegisteredCommands: usize,

	/// Number of distinct wire names.
	pub UniqueWireNames: usize,

	/// Wire names of handlers gated by `#[cfg(feature = "...")]`.
	pub GatedCommands: Vec<String>,

	/// Sorted webview permission identifiers derived from authored sources.
	pub RequiredPermissions: Vec<String>,

	/// Capability identifiers emitted by the generator.
	pub Capabilities: Vec<String>,

	/// CSP directive names rendered into the typed Rust table.
	pub CspDirectives: Vec<String>,

	/// Number of resolved Land profiles in the per-profile projection.
	pub ProfileCount: usize,

	/// Number of distinct deduplicated profile security surfaces.
	pub ProfileSurfaces: usize,

	/// One row per resolved profile: identifiers, surface index and counts.
	pub Profiles: Vec<ProfileManifestRow>,

	/// Number of static MIME rows.
	pub MIMERows: usize,

	/// Every generated artefact with its digest and size.
	pub Artifacts: Vec<ManifestArtifact>,
}

/// Validates one SurfaceManifest row: Schema is required.
pub fn Fn(Body: &Struct) -> Result<(), String> {
	if Body.Schema.trim().is_empty() {
		return Err(String::from(
			"ConfigurationSurfaceManifest: Schema is required",
		));
	}

	Ok(())
}

// Canonical ConfigurationSurfaceManifest Container kind (`Body =
// SurfaceManifest`).
Common::Define_Notice_Kind!(
	SurfaceManifestKind,
	"ConfigurationSurfaceManifest",
	Struct,
	Columns = [
		"Schema",
		"Descriptor",
		"RegisteredCommands",
		"UniqueWireNames",
		"GatedCommands",
		"RequiredPermissions",
		"Capabilities",
		"CspDirectives",
		"ProfileCount",
		"ProfileSurfaces",
		"Profiles",
		"MIMERows",
		"Artifacts"
	],
	Validate = Fn
);

/// Canonical Container row for one SurfaceManifest.
pub type Type = Common::Notice::Row<SurfaceManifestKind>;

impl Struct {
	/// Wraps this SurfaceManifest row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(
			format!("ConfigurationSurfaceManifest:{}", self.Schema),
			self.clone(),
		)
	}
}

use crate::Tools::TauriSurface::Manifest::Row::ManifestArtifact::Struct as ManifestArtifact;
use crate::Tools::TauriSurface::Profile::Row::ProfileManifestRow::Struct as ProfileManifestRow;
