//! # Runtime::Shell::Environment::Push: add one PATH entry when it is not already present

/// Add one entry when it is not already present.
pub(super) fn Fn(Into: &mut Vec<PathBuf>, At: &Std_Path) {
	if !Into.iter().any(|Each| Each.as_path() == At) {
		Into.push(At.to_path_buf());
	}
}

use std::path::{Path as Std_Path, PathBuf};
