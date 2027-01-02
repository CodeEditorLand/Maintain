//! # Tools::TauriSurface::Profile::Projection::For: derive the profile-exact projection for one named profile from the repository sources; used by the opt-in build override to inline the active capability without trusting a possibly stale generated file.
//!
//! ## Contract
//!
//! - `Fn`: Derive the profile-exact projection for one named profile from the repository sources; used by the opt-in build override to inline the active capability without trusting a possibly stale generated file.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared contract.

/// Derive the profile-exact projection for one named profile from the
/// repository sources; used by the opt-in build override to inline the active
/// capability without trusting a possibly stale generated file.
///
/// # Errors
///
/// Returns a message when the surface cannot be rendered or the profile is
/// not a resolved Land profile.
pub fn Fn(
	Root: &std::path::Path,

	Profile: &str,
) -> Result<ProfileProjection, String> {
	let Rendered = RenderArtifacts(Root)?;

	Rendered
		.Profiles
		.into_iter()
		.find(|Each| Each.Profile == Profile)
		.ok_or_else(|| {
			format!(
				"TauriSurface: profile \"{Profile}\" is not a resolved Land profile"
			)
		})
}

use crate::Tools::TauriSurface::Profile::Row::ProfileProjection::Struct as ProfileProjection;
use crate::Tools::TauriSurface::Surface::Render::All::Fn as RenderArtifacts;
