//! # Script::Release::Sign::Support::Command::Setting: One environment setting, or the shell's default.

/// One environment setting, or the shell's default.
pub(crate) fn Fn(Key: &str, Fallback: &str) -> String {
	match Hosted::Environment::Read::String(Key) {
		Some(Value) if !Value.is_empty() => Value,

		_ => Fallback.to_string(),
	}
}

use ::Runtime::Command;
