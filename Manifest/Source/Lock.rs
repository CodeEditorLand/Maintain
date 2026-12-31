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
//! Implementation detail: `LockFile::Const`, `Field::Fn`, `Newer::Fn` and
//! `Numbers::Fn` are used by `Fn` alone.

mod LockFile;

mod Field;

mod Newer;

mod Numbers;

/// The highest version each package name resolved to.
///
/// # Errors
///
/// Returns `Enum::Manifest` carrying the path when `Cargo.lock` exists but
/// cannot be read.
pub fn Fn(LandRoot:&Path) -> ErrorResultType<BBTreeMap<String, String>> {
	let At = LandRoot.join(crate::Lock::LockFile::Const);

	if !At.is_file() {
		return Ok(BBTreeMap::new());
	}

	let Text = Hosted::Scan::File::Text(&At).map_err(|Cause| {
		RuntimeErrorEnum::Manifest(format!("{}: {}", At.display(), Cause))
	})?;

	let mut Out:BBTreeMap<String, String> = BBTreeMap::new();

	let mut Name = String::new();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		match crate::Lock::Field::Fn(Trimmed, "name = \"") {
			Some(Found) => {
				Name = Found;

				continue;
			},

			None => {},
		}

		match crate::Lock::Field::Fn(Trimmed, "version = \"") {
			Some(Found) => {
				if Name.is_empty() {
					continue;
				}

				let Better = match Out.get(&Name) {
					Some(Previous) => {
						crate::Lock::Newer::Fn(&Found, Previous)
					},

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

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};
