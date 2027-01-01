//! # Debug::Manifests: print manifest counts per ecosystem
//!
//! ## Contract
//!
//! - `Fn(LandRoot, Resolved) -> Error::Result::Type<()>`: prints how many
//!   manifests of each ecosystem the policy lets see.
//!
//! ## Limits
//!
//! - Does not write; reads `Policy::Scope::Discover`.

/// Print how many manifests of each ecosystem the policy lets see.
pub(in crate::Debug) fn Fn(
	LandRoot: &Path,

	Resolved: &crate::Policy::MaintainPolicy,
) -> ErrorResultType<()> {
	let Found = crate::Policy::Scope::Discover::Fn(LandRoot, Resolved)?;

	for Each in [
		Kind::ManifestKindEnum::Cargo,
		Kind::ManifestKindEnum::NPM,
		Kind::ManifestKindEnum::Python,
	] {
		let Count = Found.iter().filter(|Row| Row.Kind == Each).count();

		println!("manifest\t{}\t{}", super::Word::Fn(&Each), Count);
	}

	println!("manifest\ttotal\t{}", Found.len());

	Ok(())
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Manifest::Kind;
