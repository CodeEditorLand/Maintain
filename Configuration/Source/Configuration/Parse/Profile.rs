//! # Configuration::Parse::Profile: validate a profile name
//!
//! ## What this is
//!
//! Trims a profile name, lower-cases it, and refuses an empty name or one
//! that carries a space.
//!
//! ## Why it exists
//!
//! A profile name is a key in the configuration file, so a name the file
//! cannot hold must be refused at the command line rather than at lookup
//! time. Sharing the rule means every command refuses it the same way.
//!
//! ## What it refuses
//!
//! - An empty name: a profile with no name is not a key.
//! - A space: the name is one token.
//! - A silent repair: a bad name is an error, not a guess.

/// Validate and normalise a profile name.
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
