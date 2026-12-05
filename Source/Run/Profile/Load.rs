
//! # Run::Profile::Load: the profile loader
//!
//! ## What this is
//!
//! The one reader of the `profiles` block of a configuration file: every
//! entry that parses, keyed by its declared name.
//!
//! ## Why it exists
//!
//! A profile that does not parse must not abort the whole load, or one typo
//! hides every other profile. The loader keeps the entries that parse and
//! returns them, so a listing still works.
//!
//! ## What it refuses
//!
//! - A second reader: the file is read here and nowhere else.
//! - A fatal entry: an unparsable profile is skipped, not fatal.
//! - A renamed key: the block is `profiles`.

use std::collections::HashMap;
use std::path::Path;

use crate::Run::Error::{Enum, Result::Type};
use crate::Run::Profile::Entry::Struct as Profile;

/// Load every profile a configuration file declares.
pub fn Fn(ConfigPath:&Path) -> Type<HashMap<String, Profile>> {
	let Content = std::fs::read_to_string(ConfigPath).map_err(|_Cause| {
		Enum::ConfigNotFound(ConfigPath.to_path_buf())
	})?;

	let Config:serde_json::Value =
		serde_json::from_str(&Content).map_err(|Cause| {
			Enum::ConfigParse(Cause.to_string())
		})?;

	let mut Profiles = HashMap::new();

	match Config.get("profiles").and_then(|Value| Value.as_object()) {
		Some(Declared) => {
			for (Name, Value) in Declared {
				match serde_json::from_value::<Profile>(Value.clone()) {
					Ok(Found) => {
						Profiles.insert(Name.clone(), Found);
					}

					Err(_Cause) => {}
				}
			}
		}

		None => {}
	}

	Ok(Profiles)
}
