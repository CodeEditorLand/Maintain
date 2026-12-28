//! # Script::Release::Sign::Support::Command::Setting: One environment setting, or the shell's default.

/// One environment setting, or the shell's default.
pub(crate) fn Fn(Key:&str, Fallback:&str) -> String {

	match std::env::var(Key) {
		Ok(Value) if !Value.is_empty() => Value,

		_ => Fallback.to_string(),
	}
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use crate::Runtime::{
	Command,
	Error::{Enum, Result::Type},
};
