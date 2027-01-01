//! # Runtime::Shell::Environment::Join: join the parts with the host separator

/// Join the parts with the host separator, or fall back unchanged.
pub(super) fn Fn(Parts: &[PathBuf], Fallback: &str) -> String {
	match std::env::join_paths(Parts) {
		Ok(Value) => Value.to_string_lossy().into_owned(),

		Err(_) => Fallback.to_string(),
	}
}

use std::path::PathBuf;
