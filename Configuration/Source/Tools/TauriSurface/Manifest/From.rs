//! # Tools::TauriSurface::Manifest::From: derive the typed manifest from an already rendered [`Artifacts`] value.
//!
//! ## Contract
//!
//! - `Fn`: Derive the typed manifest from an already rendered [`Artifacts`] value.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared contract.

/// Derive the typed manifest from an already rendered [`Artifacts`] value.
///
/// # Errors
///
/// Returns a read/parse error for the base Tauri config.
pub fn Fn(
	Root: &std::path::Path,

	Rendered: &Artifacts,
) -> Result<SurfaceManifest, String> {
	let BaseConfig = ::ToolsCore::TauriConfig::ReadBase(Root)?;

	let CspDirectives = BaseConfig
		.pointer("/app/security/csp")
		.and_then(|Each| Each.as_object())
		.map(|Object| Object.keys().cloned().collect::<Vec<_>>())
		.unwrap_or_default();

	let MIMERelative = Rendered
		.Descriptor
		.MIME_Table
		.clone()
		.unwrap_or_else(|| DEFAULT_MIME_TABLE.to_string());

	let MIMERows = Hosted::Scan::File::Text(&Root.join(&MIMERelative))
		.ok()
		.and_then(|Source| ParseMIMERows(&Source).ok())
		.map(|Rows| Rows.len())
		.unwrap_or(0);

	let GatedCommands = Rendered
		.Commands
		.iter()
		.filter(|Each| !Each.Cfg.is_empty())
		.map(|Each| Each.Wire.clone())
		.collect::<BBTreeSet<_>>()
		.into_iter()
		.collect::<Vec<_>>();

	let Artifacts = Rendered
		.Files
		.iter()
		.filter(|(Path, _)| Path.as_str() != CERTIFICATE)
		.map(|(Path, Text)| {
			ManifestArtifact {
				Path: Path.clone(),

				SHA256: Hosted::Digest::Bytes::Fn(Text.as_bytes()),

				Bytes: Text.len(),
			}
		})
		.collect::<Vec<_>>();

	let (Surfaces, Indices) = DedupeProfileSurfaces(&Rendered.Profiles);

	let Profiles = Rendered
		.Profiles
		.iter()
		.zip(Indices.iter())
		.map(|(Projection, Index)| {
			ProfileManifestRow {
				Name: Projection.Profile.clone(),

				CapabilityIdentifier: Projection.CapabilityIdentifier.clone(),

				PermissionIdentifier: Projection.PermissionIdentifier.clone(),

				Surface: *Index,

				AllowedCommands: Projection.AllowedCommands.len(),

				Permissions: Projection.Permissions.len(),

				CspDirectives: Projection.Csp.len(),
			}
		})
		.collect::<Vec<_>>();

	Ok(SurfaceManifest {
		Schema: "land.tauri-surface.manifest/1".to_string(),

		Descriptor: DESCRIPTOR.to_string(),

		RegisteredCommands: Rendered.Commands.len(),

		UniqueWireNames: Rendered
			.Commands
			.iter()
			.map(|Each| Each.Wire.clone())
			.collect::<BBTreeSet<_>>()
			.len(),

		GatedCommands,

		RequiredPermissions: Rendered.Required.keys().cloned().collect(),

		Capabilities: Rendered
			.Descriptor
			.Capabilities
			.keys()
			.cloned()
			.collect(),

		CspDirectives,

		ProfileCount: Rendered.Profiles.len(),

		ProfileSurfaces: Surfaces.len(),

		Profiles,

		MIMERows,

		Artifacts,
	})
}

use bbtree::unsync::BBTreeSet;

use crate::Tools::TauriSurface::Constant::Artifact::Certificate::Const as CERTIFICATE;
use crate::Tools::TauriSurface::Constant::Source::DefaultMimeTable::Const as DEFAULT_MIME_TABLE;
use crate::Tools::TauriSurface::Constant::Source::Descriptor::Const as DESCRIPTOR;
use crate::Tools::TauriSurface::Manifest::Row::ManifestArtifact::Struct as ManifestArtifact;
use crate::Tools::TauriSurface::Manifest::Row::SurfaceManifest::Struct as SurfaceManifest;
use crate::Tools::TauriSurface::Mime::Parse::Fn as ParseMIMERows;
use crate::Tools::TauriSurface::Profile::Resolve::Surfaces::Fn as DedupeProfileSurfaces;
use crate::Tools::TauriSurface::Profile::Row::ProfileManifestRow::Struct as ProfileManifestRow;
use crate::Tools::TauriSurface::Surface::Artifacts::Struct as Artifacts;
