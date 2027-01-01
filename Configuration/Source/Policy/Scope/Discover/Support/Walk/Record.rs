//! # Policy::Scope::Discover::Record: The manifest `At` declares, when its name and its directory make it one.
//!
//! ## Contract
//!
//! - `Fn`: The manifest `At` declares, when its name and its directory make it
//!   one.
//!
//! ## Limits
//!
//! - One leaf of `Policy::Scope::Discover`; the parent module owns the shared
//!   contract.

/// The manifest `At` declares, when its name and its directory make it one.
pub fn Fn(LandRoot:&Path, At:&Path) -> Option<ManifestManifest> {

	let Rel = crate::Policy::Scope::Discover::Support::Path::Below::Fn(
		At.strip_prefix(LandRoot).ok()?,
	);

	let Ecosystem =
		crate::Policy::Scope::Discover::Support::Walk::Classify::Fn(&Rel)?;

	let Directory = At.parent()?.to_path_buf();

	// A Python manifest is one only when the directory it sits in declares
	// its requirements, which is the rule the policy's Python scope states.
	match Ecosystem == Kind::ManifestKindEnum::Python
		&& !Directory.join("requirements.txt").is_file()

	{
		true => return None,

		false => {},
	}

	let Scope = match Rel.rfind('/') {
		Some(At) => Rel[..At].to_string(),

		None => ".".to_string(),
	};

	Some(ManifestManifest {
		Dependent:Rel.starts_with("Dependency/"),

		Directory,

		Kind:Ecosystem,

		Path:At.to_path_buf(),

		Scope,
	})
}

use std::path::Path;

use prun::Crawl::Request::Respect;

use ::Manifest::{
	Kind,
	ManifestManifest,
};
