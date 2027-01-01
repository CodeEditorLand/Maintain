//! # Build::Transaction::Edit::Plist: inject `LSEnvironment` into `Info.plist`
//!
//! ## Contract
//!
//! - `Fn(&Path, &BBTreeMap<String, String>) -> Result<bool, Enum>`: parses the
//!   plist, replaces `LSEnvironment` with the given map, and writes canonical
//!   XML with tab indentation and a trailing newline only when the bytes
//!   differ.
//! - `MUST` replace the `LSEnvironment` dictionary, never append a duplicate.
//! - Refuses a non-dictionary root (mechanism: `Result` with `Enum::IO`).
//! - Refuses read, parse and write errors (mechanism: `Result` via `?` into
//!   `Enum`).
//!
//! ## Limits
//!
//! - Does not preserve non-XML plist formatting or comments; output is
//!   canonical XML.
//! - Does not remove `LSEnvironment` for an empty map; it writes an empty
//!   dictionary.
//!
//! Implementation detail: `BuildEnvironmentDict` and `WritePlist` are the two
//! steps `Fn` performs, and no other definition calls them.

/// Replace `LSEnvironment` in an `Info.plist` and report whether it changed.
///
/// # Errors
///
/// Returns `Enum::IO` when the root is not a dictionary, and an `Enum`
/// conversion when the file cannot be read, parsed or written.
pub fn Fn(
	File:&Path,

	EnvironmentVariables:&BBTreeMap<String, String>,
) -> Result<bool, BuildError> {

	let Handle = std::fs::File::open(File)?;

	let mut Root:Value = plist::from_reader(Handle)?;

	let Dict = Root.as_dictionary_mut().ok_or_else(|| {
		BuildError::IO(std::io::Error::new(
			std::io::ErrorKind::InvalidData,

			"Root plist is not a dictionary",
		))
	})?;

	// Build the new LSEnvironment dictionary as a plist value.
	let EnvironmentDict =
		Value::Dictionary(BuildEnvironmentDict(EnvironmentVariables));

	// Return early when the existing value already matches exactly.
	match Dict.get("LSEnvironment") {
		Some(Existing) => {
			match *Existing == EnvironmentDict {
				true => {
					return Ok(false);
				},

				false => {},
			}
		},

		None => {},
	}

	// Insert or replace.
	Dict.insert("LSEnvironment".to_string(), EnvironmentDict);

	let Written = WritePlist(File, &Root)?;

	match Written {
		true => {
			Report::Detail(
				Word::Changed,

				&[&format!("Updated LSEnvironment in {}", File.display())],
			);
		},

		false => {},
	}

	Ok(Written)
}

pub mod BuildEnvironmentDict;

pub mod WritePlist;

#[cfg(test)]
mod Tests {
	use super::Fn;

	#[test]
	fn parses_large_plist_and_reports_changes() {
		let Root = std::env::temp_dir().join(format!(
			"land-edit-plist-{}",

			std::process::id()
		));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("temp root");

		let Config = Root.join("Info.plist");

		let Padding = "x".repeat(200_000);

		let Text = format!(
			"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n\t<key>CFBundleName</key>\n\t<string>Land</string>\n\t<key>Pad</key>\n\t<string>{Padding}</string>\n</dict>\n</plist>\n"
		);

		std::fs::write(&Config, Text).expect("plist write");

		let mut Environment = bbtree::unsync::BBTreeMap::new();

		Environment.insert(String::from("LAND_TRACE"), String::from("1"));

		assert!(matches!(Fn(&Config, &Environment), Ok(true)));

		let Written = std::fs::read(&Config).expect("written plist");

		let Parsed:plist::Value =
			plist::from_bytes(&Written).expect("parse written");

		let Values = Parsed
			.as_dictionary()
			.and_then(|Each| Each.get("LSEnvironment"))
			.and_then(plist::Value::as_dictionary)
			.expect("LSEnvironment dictionary");

		assert_eq!(
			Values.get("LAND_TRACE").and_then(plist::Value::as_string),

			Some("1")
		);

		assert!(matches!(Fn(&Config, &Environment), Ok(false)));

		assert!(Fn(&Root.join("missing.plist"), &Environment).is_err());

		let _ = std::fs::remove_dir_all(&Root);
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use plist::{
	Dictionary,
	Value,
};

use Evidential::Record::Word::Enum::RecordWord as Word;

use ::Runtime::Report;

use ::BuildError::BuildError;

use crate::Build::{
	Transaction::Edit::Plist::{
		BuildEnvironmentDict::Fn as BuildEnvironmentDict,
		WritePlist::Fn as WritePlist,
	},
};
