//! # Serve::Resolve: resolve one candidate inside its base, refusing traversal
//!
//! ## Contract
//!
//! - `Fn(Root, Candidate) -> Option<PathBuf>`: resolves the candidate under
//!   `Root/Host` for `Base::Host` or `Root` for `Base::Tree`, lexically
//!   normalizes `.` and `..`, refuses a target outside its base and returns the
//!   path only when it is a regular file (`metadata` follows symlinks).
//! - `Make_Absolute(Path) -> PathBuf`: makes a path absolute against the
//!   current directory and normalizes it lexically.
//!
//! ## Limits
//!
//! - Lexical only: it does not canonicalize symlinks; containment is checked on
//!   the path text, matching the Node host's `resolve` + `startsWith`.

use std::path::{Component, Path, PathBuf};

use super::MapPath::{Base, Candidate};

/// Resolve one candidate inside its base, refusing traversal outside the base.
pub fn Fn(Root: &Path, Each: &Candidate) -> Option<PathBuf> {

	if Each.Relative.starts_with('/') || Each.Relative.starts_with('\\') {
		return None;
	}

	let Base_Path = match Each.Base {
		Base::Host => Normalize(&Root.join("Host")),

		Base::Tree => Normalize(Root),
	};

	let Target = Normalize(&Base_Path.join(&Each.Relative));

	if Target != Base_Path && !Target.starts_with(&Base_Path) {
		return None;
	}

	match std::fs::metadata(&Target) {
		Ok(Metadata) if Metadata.is_file() => Some(Target),

		_ => None,
	}
}

/// Make a path absolute against the current directory and normalize it.
pub fn Make_Absolute(Path: &Path) -> PathBuf {

	let Joined = match Path.is_absolute() {
		true => Path.to_path_buf(),

		false => {
			std::env::current_dir()
				.unwrap_or_else(|_| PathBuf::from("."))
				.join(Path)
		},
	};

	Normalize(&Joined)
}

fn Normalize(Path: &Path) -> PathBuf {

	let mut Out = PathBuf::new();

	for Each in Path.components() {
		match Each {
			Component::CurDir => {},

			Component::ParentDir => {
				let _ = Out.pop();
			},

			Other => Out.push(Other.as_os_str()),
		}
	}

	Out
}
