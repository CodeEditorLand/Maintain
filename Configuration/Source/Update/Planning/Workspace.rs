//! # Update::Planning::Workspace: does a manifest own a Cargo workspace
//!
//! ## Contract
//!
//! - `Fn(At:&Path) -> bool`: true when a line of the manifest at `At`, trimmed,
//!   equals `[workspace]`.
//! - `MUST` answer from the file text, never from the path or directory name
//!   (mechanism: reads `At` and scans its lines).
//! - `MUST` treat a missing or unreadable manifest as owning nothing
//!   (mechanism: `Take_Ok_Or(..., return false)`).
//! - `MUST NOT` recognise any other header spelling (mechanism: exact
//!   comparison against `Header::Const`).
//!
//! ## Limits
//!
//! - Does not parse TOML; a header inside a comment or string that trims to
//!   `[workspace]` would match, and `[workspace.dependencies]` does not.
//! - Does not walk the tree or decide membership; only answers for one file.
//!
//! Implementation detail: `Header::Const` is used by `Fn` alone, and no other
//! module may restate it.

pub mod Header;

/// Report whether the manifest at `At` owns a Cargo workspace.
pub fn Fn(At:&Path) -> bool {

	let Ok(Handle) = fs::File::open(At) else {
		return false;
	};

	let mut Found = false;

	let mut Valid = true;

	for Line in std::io::BufReader::new(Handle).lines() {
		match Line {
			Ok(Line) => {
				if Line.trim() == Header::Const {
					Found = true;
				}
			},

			Err(_) => {
				Valid = false;

				break;
			},
		}
	}

	Valid && Found
}

#[cfg(test)]
mod Tests {
	use super::Fn;

	#[test]
	fn streams_large_manifest_and_ignores_invalid_utf8() {
		let Root = std::env::temp_dir().join(format!(
			"land-update-workspace-{}",

			std::process::id()
		));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("temp root");

		let Manifest = Root.join("Cargo.toml");

		let Padding = "x".repeat(200_000);

		std::fs::write(
			&Manifest,

			format!(
				"[package]\nname = \"x\"\n# {Padding}\n[workspace]\nmembers = []\n"
			),
		)
		.expect("manifest write");

		assert!(Fn(&Manifest));

		assert!(!Fn(&Root.join("missing.toml")));

		let Invalid = Root.join("invalid.toml");

		let mut Bad = b"[workspace]\n".to_vec();

		Bad.extend_from_slice(&[0xffu8; 4]);

		std::fs::write(&Invalid, Bad).expect("invalid write");

		assert!(!Fn(&Invalid));

		let Other = Root.join("other.toml");

		std::fs::write(&Other, "[workspace.dependencies]\nfoo = \"1\"\n")
			.expect("other write");

		assert!(!Fn(&Other));

		let _ = std::fs::remove_dir_all(&Root);
	}
}

use std::io::BufRead;

use std::{fs, path::Path};
