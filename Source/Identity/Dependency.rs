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
//!   so the reader refuses instead of reporting an empty digest as complete.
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
	let At = std::path::PathBuf::from(&Inventory.Lock);

	let Text = std::fs::read_to_string(&At).map_err(|Each| {
		super::Error::Enum::IO(format!("{}: {Each}", At.display()))
	})?;

	let Name =
		Domain::Name::Fn(Domain::Question::Enum::Dependency, &Schema, Profile);

	Ok(Coverage::Enum::Complete(Seal::Fn(Profile, &Name, Text.as_str())))
}
