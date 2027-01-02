//! # Provenance::Check::Context::Source_Exists: flag whether one generator source exists

/// Flag whether one generator source is declared and present under `Root`.
pub(super) fn Fn(Root: &Path, Source: &str) -> &'static str {
	match Source.is_empty() || Root.join(Source).is_file() {
		true => "1",

		false => "0",
	}
}

use std::path::Path;
