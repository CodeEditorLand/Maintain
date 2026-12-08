//! # Identity::Dependency: the resolution the build was made with
//!
//! ## What this is
//!
//! The digest of the workspace lockfile, sealed under the `Dependency`
//! question, the record's schema and one profile, as a domain with `Complete`
//! coverage.
//!
//! ## Why it exists
//!
//! A build's bytes depend on which versions resolved, not on which versions
//! were asked for. The lockfile is the one file that states the resolution, so
//! its digest is the whole answer - and a build whose lockfile moved is a
//! different build even when every source file is identical.
//!
//! ## What it refuses
//!
//! - A manifest: `Cargo.toml` states a range, and a range is not a resolution.
//! - A per-crate answer: the workspace resolves one graph, so one lockfile
//!   answers for every member.
//! - A missing lockfile: a library with no lockfile has no resolution to state,
//!   so the reader refuses and the capture records the domain as `Unresolved`
//!   instead of an empty digest claimed as complete. The build still succeeds,
//!   and the absence is a declared negative lookup, so creating the file moves
//!   the identity.
//! - An absolute path in the value: the digest is over the bytes, so where the
//!   file sat never enters it.
//! - A digest of a parsed manifest: the lockfile's own text is the value, and
//!   the text is what the closed canonical trait seals.
//!
//! Implementation detail: `Name` and `At` are used by `Fn` alone.

use super::{Coverage, Digest, Domain, Inventory, Profile, Schema, Seal};

/// The dependency resolution of the workspace the package belongs to.
pub fn Fn(
	Schema:Schema::Type,

	Profile:Profile::Enum,

	Inventory:&Inventory::Struct,
) -> super::Error::Result::Type<Domain::Struct> {
	let At = match &Inventory.Lock {
		Some(Each) => std::path::PathBuf::from(Each),

		None => {
			// The nearest declared absence is the first path that was probed,
			// so the refusal can say where the resolution was looked for.
			let Probe = Inventory
				.Absent
				.first()
				.cloned()
				.unwrap_or_else(|| "the package".to_string());

			return Err(super::Error::Enum::Refused(format!(
				"no Cargo.lock at {Probe} or above it, so no resolution can \
				 be named"
			)));
		},
	};

	let Text = std::fs::read_to_string(&At).map_err(|Each| {
		super::Error::Enum::IO(format!("{}: {Each}", At.display()))
	})?;

	let Name =
		Domain::Name::Fn(Domain::Question::Enum::Dependency, &Schema, Profile);

	Ok(Coverage::Enum::Complete(Seal::Fn(Profile, &Name, Text.as_str())))
}
