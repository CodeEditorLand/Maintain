//! # Configuration::Parse::Profile: validate a profile name
//!
//! ## Contract
//!
//! - `Fn(Text) -> Result<String, String>`: trims `Text`, lower-cases it and
//!   returns the result.
//! - Refuses an empty name and a name containing an ASCII space (mechanism:
//!   `Result` and the `match` on `is_empty` / `contains(' ')`).
//!
//! ## Limits
//!
//! - Does not reject other whitespace (tabs, newlines) beyond the trim at the
//!   ends.
//! - Does not resolve an alias or check that the profile exists in the file.

/// Validate and normalise a profile name.
///
/// # Errors
///
/// Returns `Err` when the trimmed name is empty or still contains a space.
pub(crate) fn Fn(Text:&str) -> Result<String, String> {

	let Name = Text.trim().to_lowercase();

	match Name.is_empty() {
		true => return Err("Profile name cannot be empty".to_string()),

		false => {},
	}

	match Name.contains(' ') {
		true => return Err("Profile name cannot contain spaces".to_string()),

		false => {},
	}

	Ok(Name)
}
