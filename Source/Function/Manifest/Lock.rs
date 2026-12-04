//=============================================================================//
// File Path: Element/Maintain/Source/Function/Manifest/Lock.rs
//=============================================================================//
// Module: Lock
//
// Brief Description: Read what a `Cargo.lock` resolved, one version per name.
//
// WHY THIS EXISTS:
// ================
//
// A manifest states what a crate allows; the lock file states what the
// solver actually chose. A pass that widens a requirement needs the second
// answer to know whether the range it found is already satisfied, and a
// crate can appear more than once in one lock file at different versions,
// so the file cannot be read as a list of pairs. This module reduces it to
// the one answer a comparison needs: the highest version each name
// resolved to.
//
// WHAT IT REFUSES:
// ================
//
// - A missing file: a tree with no lock file yields an empty map, because
//   an unresolved workspace is a state the caller reports, not an error.
// - A duplicate: the highest version wins, decided by numeric release
//   order, so the answer does not depend on which block came first.
// - A parsed document: the file is scanned line by line, because the
//   format's own `[[package]]` blocks are the only structure that matters.
//=============================================================================//

use std::{collections::BTreeMap, fs, path::Path};

use crate::Interface::Error::{Error, Result};

/// The file the resolved versions live in, relative to the Land root.
const LockFile:&str = "Cargo.lock";

/// The highest version each package name resolved to.
pub fn Fn(LandRoot:&Path) -> Result<BTreeMap<String, String>> {
	let At = LandRoot.join(LockFile);

	if !At.is_file() {
		return Ok(BTreeMap::new());
	}

	let Text = fs::read_to_string(&At).map_err(|Cause| {
		Error::Manifest(format!("{}: {}", At.display(), Cause))
	})?;

	let mut Out:BTreeMap<String, String> = BTreeMap::new();
	let mut Name = String::new();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		match Field(Trimmed, "name = \"") {
			Some(Found) => {
				Name = Found;

				continue;
			}

			None => {}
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
			}

			None => {}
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

	for (Index, Part) in Version
		.split(|Each:char| Each == '.' || Each == '-' || Each == '+')
		.take(3)
		.enumerate()
	{
		Out[Index] = Part.parse::<u64>().unwrap_or(0);
	}

	Out
}
