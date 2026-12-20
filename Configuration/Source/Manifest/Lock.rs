//! # Manifest::Lock: what a `Cargo.lock` resolved, one version per name
//!
//! ## Contract
//!
//! - `Fn(LandRoot) -> Type<BBTreeMap<String, String>>`: scan `Cargo.lock` and
//!   return the highest resolved version per package name.
//! - `MUST` return an empty map when `Cargo.lock` is absent.
//! - `MUST` keep the highest version by numeric release order when a name
//!   appears more than once.
//! - Refuses a read failure as `Enum::Manifest` carrying the path (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Compares only the first three numeric parts; a prerelease or build suffix
//!   does not affect ordering.
//! - Scans lines matching `name = "..."` and `version = "..."`; does not parse
//!   the lock file as TOML.
//!
//! Because: a manifest states what a crate allows, while the lock states what
//! the solver chose.
//!
//! Implementation detail: `LockFile`, `Field`, `Newer` and `Numbers` are used
//! by `Fn` alone.

use std::{fs, path::Path};

use bbtree::unsync::BBTreeMap;

use crate::Runtime::Error::{Enum, Result::Type};

/// The file the resolved versions live in, relative to the Land root.
const LockFile:&str = "Cargo.lock";

/// The highest version each package name resolved to.
///
/// # Errors
///
/// Returns `Enum::Manifest` carrying the path when `Cargo.lock` exists but
/// cannot be read.
pub fn Fn(LandRoot:&Path) -> Type<BBTreeMap<String, String>> {

	let At = LandRoot.join(LockFile);

	if !At.is_file() {
		return Ok(BBTreeMap::new());
	}

	let Text = fs::read_to_string(&At).map_err(|Cause| {
		Enum::Manifest(format!("{}: {}", At.display(), Cause))
	})?;

	let mut Out:BBTreeMap<String, String> = BBTreeMap::new();

	let mut Name = String::new();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		match Field(Trimmed, "name = \"") {
			Some(Found) => {
				Name = Found;

				continue;
			},

			None => {},
		}

		match Field(Trimmed, "version = \"") {
			Some(Found) => {
				if Name.is_empty() {
					continue;
				}

				let Better = match Out.get(&Name) {
					Some(Previous) => Newer(&Found, Previous),

					None => true,
				};

				if Better {
					Out.insert(Name.clone(), Found);
				}

				Name.clear();
			},

			None => {},
		}
	}

	Ok(Out)
}

/// The quoted value of a `key = "..."` line.
fn Field(Line:&str, Prefix:&str) -> Option<String> {

	let Rest = Line.strip_prefix(Prefix)?;

	let End = Rest.rfind('"')?;

	Some(Rest[..End].to_string())
}

/// Whether `Left` names a higher release than `Right`.
fn Newer(Left:&str, Right:&str) -> bool {

	let A = Numbers(Left);

	let B = Numbers(Right);

	for Index in 0..3 {
		if A[Index] != B[Index] {
			return A[Index] > B[Index];
		}
	}

	false
}

/// The first three numeric parts of a version, absent ones as zero.
fn Numbers(Version:&str) -> [u64; 3] {

	let mut Out = [0u64; 3];

	for (Index, Part) in Version.split(['.', '-', '+']).take(3).enumerate() {
		Out[Index] = Part.parse::<u64>().unwrap_or(0);
	}

	Out
}
