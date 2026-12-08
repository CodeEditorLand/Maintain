//! # Identity::Dependency: the resolution the build was made with
//!
//! ## What this is
//!
//! The digest of the workspace lockfile, as a domain with `Complete` coverage.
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
//!
//! Implementation detail: `Domain` and `Find` are used by `Fn` alone.

use std::path::PathBuf;

/// The domain string every dependency digest is separated by.
const Domain:&str = "Land.Identity.Dependency.v1";

/// The dependency resolution of the workspace the package belongs to.
pub fn Fn() -> super::Error::Result::Type<super::Domain::Struct> {
	let At = Find()?;

	let Text = std::fs::read_to_string(&At).map_err(|Each| {
		super::Error::Enum::IO(format!("{}: {Each}", At.display()))
	})?;

	Ok(super::Domain::Struct {
		Digest:super::Seal::Fn(Domain, &Text),
		Coverage:super::Coverage::Enum::Complete,
	})
}

/// The nearest lockfile above the package, which is the workspace's.
fn Find() -> super::Error::Result::Type<PathBuf> {
	let mut At = std::env::current_dir().map_err(|Each| {
		super::Error::Enum::IO(format!(
			"the package directory is unreadable: {Each}"
		))
	})?;

	loop {
		let Lock = At.join("Cargo.lock");

		match Lock.is_file() {
			true => return Ok(Lock),

			false => {},
		}

		match At.pop() {
			true => {},

			false => {
				return Err(super::Error::Enum::Refused(
					"no Cargo.lock above the package, so no resolution can be \
					 named"
						.to_string(),
				));
			},
		}
	}
}
