//! # RunProfile::Resolve::Load: the profile loader
//!
//! ## Contract
//!
//! - `Fn(ConfigPath:&Path) -> Type<BBTreeMap<String, Profile>>`: read
//!   `ConfigPath` as JSON, parse the `profiles` object, and return every entry
//!   that deserializes as a `Profile`, keyed by the object key.
//! - `MUST` return `Err(Enum::ConfigNotFound)` when the file cannot be read and
//!   `Err(Enum::ConfigParse)` when the text is not JSON (mechanism: `map_err`
//!   into `Result`).
//! - `MUST` skip an entry that does not deserialize as a `Profile` instead of
//!   failing the load (mechanism: `match serde_json::from_value` with an empty
//!   `Err` arm).
//! - `MUST` key each profile by its declared object key, not by `Profile.Name`
//!   (mechanism: `Profiles.insert(Name.clone(), Found)`).
//! - `MUST` return an empty map when `profiles` is absent or not an object
//!   (mechanism: `match ... Objected` with a `None` arm).
//!
//! ## Limits
//!
//! - Does not report which entries were skipped; a malformed entry is silently
//!   omitted.
//! - Does not validate a loaded profile; `RunProfile::Apply::Validate` owns
//!   that.

/// Load every profile a configuration file declares.
///
/// # Errors
///
/// Returns `Enum::ConfigNotFound` when `ConfigPath` cannot be read and
/// `Enum::ConfigParse` when its text is not valid JSON.
pub fn Fn(ConfigPath: &Path) -> RunErrorResultType<BBTreeMap<String, Profile>> {
	let Content = Hosted::Scan::File::Text(ConfigPath).map_err(|_Cause| {
		RunErrorRunError::ConfigNotFound(ConfigPath.to_path_buf())
	})?;

	let Config: serde_json::Value = serde_json::from_str(&Content)
		.map_err(|Cause| RunErrorRunError::ConfigParse(Cause.to_string()))?;

	let mut Profiles = BBTreeMap::new();

	match M!(Config |> Key("profiles") |> Objected) {
		Some(Declared) => {
			for (Name, Value) in Declared {
				match serde_json::from_value::<Profile>(Value.clone()) {
					Ok(Found) => {
						Profiles.insert(Name.clone(), Found);
					},

					Err(_Cause) => {},
				}
			}
		},

		None => {},
	}

	Ok(Profiles)
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use ::RunError::{Result::RunErrorResultType, RunErrorRunError};
use ::RunProfileModel::Entry::RunProfileModelEntryRow as Profile;
