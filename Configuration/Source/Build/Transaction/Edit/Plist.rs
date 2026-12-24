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
) -> Result<bool, Enum> {
	let Data = fs::read(File)?;

	let mut Root:Value = plist::from_bytes(&Data)?;

	let Dict = Root.as_dictionary_mut().ok_or_else(|| {
		Enum::IO(std::io::Error::new(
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

use std::{fs, path::Path};
use bbtree::unsync::BBTreeMap;
use plist::{Dictionary, Value, XmlWriteOptions};
use Evidential::Record::Word::Enum::Enum as Word;
use crate::{Build::Contract::Error::Enum, Runtime::Report};

use crate::Build::Transaction::Edit::Plist::BuildEnvironmentDict::Fn as BuildEnvironmentDict;
use crate::Build::Transaction::Edit::Plist::WritePlist::Fn as WritePlist;
