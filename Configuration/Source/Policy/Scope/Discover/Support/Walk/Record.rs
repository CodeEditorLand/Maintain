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
pub fn Fn(LandRoot:&Path, At:&Path) -> Option<Struct> {
	let Rel = crate::Policy::Scope::Discover::Support::Path::Below::Fn(
		At.strip_prefix(LandRoot).ok()?,
	);

	let Ecosystem =
		crate::Policy::Scope::Discover::Support::Walk::Classify::Fn(&Rel)?;

	let Directory = At.parent()?.to_path_buf();

	// A Python manifest is one only when the directory it sits in declares
	// its requirements, which is the rule the policy's Python scope states.
	match Ecosystem == Kind::Enum::Python
		&& !Directory.join("requirements.txt").is_file()
	{
		true => return None,

		false => {},
	}

	let Scope = match Rel.rfind('/') {
		Some(At) => Rel[..At].to_string(),

		None => ".".to_string(),
	};

	Some(Struct {
		Dependent:Rel.starts_with("Dependency/"),

		Directory,

		Kind:Ecosystem,

		Path:At.to_path_buf(),

		Scope,
	})
}

use std::path::{Component, Path};

use prun::Crawl::{
	self,
	Entry::Struct as Entry,
	Request::{Respect, Struct as Request},
};

use ::Generator::Runtime::Error::Result::Type;
use crate::Manifest::{Kind, Struct};
