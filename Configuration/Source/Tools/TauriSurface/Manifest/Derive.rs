//! # Tools::TauriSurface::Manifest::Derive: derive the typed Tauri surface manifest from the repository's sources.
//!
//! ## Contract
//!
//! - `Fn`: Derive the typed Tauri surface manifest from the repository's sources.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared contract.

/// Derive the typed Tauri surface manifest from the repository's sources.
///
/// # Errors
///
/// Returns the same source/parse errors as [`RenderArtifacts`].
pub fn Fn(Root: &std::path::Path) -> Result<SurfaceManifest, String> {
	let Rendered = RenderArtifacts(Root)?;

	ManifestFrom(Root, &Rendered)
}

use crate::Tools::TauriSurface::Manifest::From::Fn as ManifestFrom;
use crate::Tools::TauriSurface::Manifest::Row::SurfaceManifest::Struct as SurfaceManifest;
use crate::Tools::TauriSurface::Surface::Render::All::Fn as RenderArtifacts;
