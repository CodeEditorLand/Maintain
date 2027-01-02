//! # Provenance::Digest::Declared::Clean: canonical declared-input path

pub fn Fn(Declared: &str) -> &str {
	let Trimmed = Declared.trim();

	match Trimmed.find(" (") {
		Some(At) => Trimmed[..At].trim(),

		None => Trimmed,
	}
}
