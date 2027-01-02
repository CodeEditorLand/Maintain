//! # Tools::TauriSurface::Profile::Resolve::Surfaces: collapse profile projections onto deduplicated surfaces, in first-profile order; returns the surface table and the surface index of every profile.
//!
//! ## Contract
//!
//! - `Fn`: Collapse profile projections onto deduplicated surfaces, in first-profile order; returns the surface table and the surface index of every profile.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared contract.

/// Collapse profile projections onto deduplicated surfaces, in first-profile
/// order; returns the surface table and the surface index of every profile.
pub fn Fn(
	Profiles: &[ProfileProjection],
) -> (Vec<ProfileSurface>, Vec<usize>) {
	let mut Surfaces: Vec<ProfileSurface> = Vec::new();

	let mut Indices: Vec<usize> = Vec::with_capacity(Profiles.len());

	for Projection in Profiles {
		let Surface = ProfileSurface {
			Permissions: Projection
				.Permissions
				.iter()
				.filter(|Each| **Each != Projection.PermissionIdentifier)
				.cloned()
				.collect(),

			AllowedCommands: Projection.AllowedCommands.clone(),

			Csp: Projection.Csp.clone(),
		};

		let Index = match Surfaces.iter().position(|Each| Each == &Surface) {
			Some(Index) => Index,

			None => {
				Surfaces.push(Surface);

				Surfaces.len() - 1
			},
		};

		Indices.push(Index);
	}

	(Surfaces, Indices)
}

use crate::Tools::TauriSurface::Profile::Row::ProfileProjection::Struct as ProfileProjection;
use crate::Tools::TauriSurface::Profile::Row::ProfileSurface::Struct as ProfileSurface;
