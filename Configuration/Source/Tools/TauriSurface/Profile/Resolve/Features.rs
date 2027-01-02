//! # Tools::TauriSurface::Profile::Resolve::Features: canonical resolved feature set of every Land profile, in profile-name order: `(profile name, Cargo profile, sorted unique Mountain features)`.
//!
//! ## Contract
//!
//! - `Fn`: Canonical resolved feature set of every Land profile, in
//!   profile-name order: `(profile name, Cargo profile, sorted unique Mountain
//!   features)`.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Canonical resolved feature set of every Land profile, in profile-name
/// order: `(profile name, Cargo profile, sorted unique Mountain features)`.
///
/// Consumes the one feature/capability graph
/// `crate::FeatureCore::Resolve::All(Root)`: each typed `FeatureSnapshot`
/// already carries the effective `CargoFeatures` (Cargo default members,
/// raw profile features, tier-derived features and the Air sidecar projection,
/// expanded through the registry `Requires` closure - `FeatureCore` implies
/// the five route gates, so `#[cfg(feature = "Route*")]` handlers such as
/// `MountainChannelFrame` are included exactly when Cargo compiles them).
/// This module never re-joins `Template::Profiles::Resolve` with
/// `CodegenTier::Output::Tier::CargoFeatures` and keeps no second profile
/// table.
///
/// # Errors
///
/// Returns a message naming the source when the FeatureCore graph cannot be
/// resolved (workspace configuration, route pairings or a profile environment).
pub fn Fn(
	Root: &std::path::Path,
) -> Result<Vec<(String, String, Vec<String>)>, String> {
	let Snapshots = crate::FeatureCore::Resolve::All(Root)?;

	let mut Out: Vec<(String, String, Vec<String>)> =
		Vec::with_capacity(Snapshots.len());

	for Snapshot in Snapshots {
		let mut Features = Snapshot.CargoFeatures;

		Features.sort();

		Features.dedup();

		Out.push((Snapshot.Profile, Snapshot.CargoProfile, Features));
	}

	Out.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	Ok(Out)
}
