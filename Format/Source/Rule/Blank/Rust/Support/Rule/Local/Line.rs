//! # Format::Rule::Blank::Rust::Local::Line: Whether `Line` is a lexicon's `local` declaration.
//!
//! ## Contract
//!
//! - `Fn`: Whether `Line` is a lexicon's `local` declaration.
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::Blank::Rust::Local`; the parent module owns the
//!   shared contract.

/// Whether `Line` is a lexicon's `local` declaration.
pub fn Fn(Line:&str) -> bool {

	let Trimmed = Line.trim();

	let Rest = M!(Let_Some(Trimmed.strip_prefix("local"), Rest, {
		return false;
	}));

	if Rest.is_empty() {
		return true;
	}

	if !Rest.starts_with(char::is_whitespace) {
		return false;
	}

	let Name = Rest.trim();

	!Name.is_empty()

		&& Name.chars().all(|Each| Each.is_alphanumeric() || Each == '_')
}
