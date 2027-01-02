//! # Tools::TauriSurface::Manifest::Certificate::Generator: render the canonical `Land.Certificate/1` provenance for one rendered surface: Deriver key, one input row per fingerprint source file, one output row per rendered artefact and the typed surface facts in `Metadata.Surface`.
//!
//! ## Contract
//!
//! - `Fn`: Render the canonical `Land.Certificate/1` provenance for one
//!   rendered surface: Deriver key, one input row per fingerprint source file,
//!   one output row per rendered artefact and the typed surface facts in
//!   `Metadata.Surface`.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Render the canonical `Land.Certificate/1` provenance for one rendered
/// surface: Deriver key, one input row per fingerprint source file, one
/// output row per rendered artefact and the typed surface facts in
/// `Metadata.Surface`.
pub(in crate::Tools::TauriSurface) fn Fn() -> Hosted::Provenance::Emit::Generator
{
	Hosted::Provenance::Emit::Generator::New(
		"Maintain Tools TauriSurface",

		<crate::Tools::Derive::TauriSurfaceDomain as Hosted::Derivation::Domain>::VERSION,

		crate::Tools::Derive::TAURI_SURFACE_DOMAIN_ID,

		REGENERATE_COMMAND,
	)
}

use crate::Tools::TauriSurface::Constant::Artifact::RegenerateCommand::Const as REGENERATE_COMMAND;
