//! # Script::Release::Notarize::Setup::Setting: One environment setting, or the shell's default.

/// One environment setting, or the shell's default.
pub(crate) fn Fn(Key:&str, Fallback:&str) -> String {
	match Hosted::Environment::Read::String(Key) {
		Some(Value) if !Value.is_empty() => Value,

		_ => Fallback.to_string(),
	}
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use ::Runtime::Command::{self, Output::Struct as Output};
