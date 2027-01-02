//! # Gate::Check::Surface::Internal::Fixture_Environment: the store fixture's environment: determinism, provenance, digests, poison detection and the test-fixture exclusion
//!
//! ## Contract
//!
//! - `Fn`: the store fixture's environment: determinism, provenance, digests,
//!   poison detection and the test-fixture exclusion.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Surface`; the parent module owns the shared
//!   contract.

/// The store fixture's environment: determinism, provenance, digests, poison
/// detection and the test-fixture exclusion.
pub fn Fn() -> Result<(), String> {
	let LandRoot =
		::Runtime::Root::Fn::Fn().map_err(|Each| Each.to_string())?;

	::Fixture::Environment::Check(
		&LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const),
		&LandRoot.join("Dependency/Microsoft/Dependency/Editor/src"),
	)
}
