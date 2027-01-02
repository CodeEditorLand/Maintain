//! # Tools::TauriSurface::Manifest::Certificate::Render: render the canonical certificate text for one rendered surface.
//!
//! ## Contract
//!
//! - `Fn`: Render the canonical certificate text for one rendered surface.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared contract.

/// Render the canonical certificate text for one rendered surface.
pub(in crate::Tools::TauriSurface) fn Fn(
	Root: &std::path::Path,

	Outputs: &[(String, String)],

	Manifest: &SurfaceManifest,
) -> Result<String, String> {
	let Certificate = Certificate_Engine(Root, Outputs, Manifest)?;

	Hosted::Provenance::Emit::JSON(&Certificate)
}

use crate::Tools::TauriSurface::Manifest::Certificate::Engine::Fn as Certificate_Engine;
use crate::Tools::TauriSurface::Manifest::Row::SurfaceManifest::Struct as SurfaceManifest;
