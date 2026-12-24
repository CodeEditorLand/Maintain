//! # Script::Release::Notarize::Setup::Setting: One environment setting, or the shell's default.

use std::{
	fs,
	path::{Path, PathBuf},
};

use crate::Runtime::{
	Command::{self, Output::Struct as Output},
	Error::{Enum, Result::Type},
};

/// One environment setting, or the shell's default.
pub(crate) fn Fn(Key:&str, Fallback:&str) -> String {
	match std::env::var(Key) {
		Ok(Value) if !Value.is_empty() => Value,

		_ => Fallback.to_string(),
	}
}
