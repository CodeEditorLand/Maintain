//! # Build::Edit::Plist: inject `LSEnvironment` into `Info.plist`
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

use std::{fs, path::Path};

use bbtree::unsync::BBTreeMap;

use plist::{Dictionary, Value, XmlWriteOptions};

use Evidential::Word;

use crate::{Build::Error::Enum, Runtime::Report};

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

/// Build a plist dictionary from environment variable pairs.
fn BuildEnvironmentDict(
	EnvironmentVariables:&BBTreeMap<String, String>,
) -> Dictionary {

	let mut Dict = Dictionary::new();

	for (Key, Item) in EnvironmentVariables {
		Dict.insert(Key.clone(), Value::String(Item.clone()));
	}

	Dict
}

/// Serialise the plist as XML and write it when the bytes differ.
fn WritePlist(File:&Path, Root:&Value) -> Result<bool, Enum> {

	// Tab indentation matches the hand-written template's style.
	let Options = XmlWriteOptions::default().indent(b'\t', 1);

	let mut Buffer = Vec::new();

	plist::to_writer_xml_with_options(&mut Buffer, &Root, &Options)?;

	// The writer adds no trailing newline; the template has one.
	match Buffer.ends_with(b"\n") {
		true => {},

		false => {
			Buffer.push(b'\n');
		},
	}

	// Compare the bytes before replacing the file.
	let Existing = fs::read(File).ok();

	match Existing.as_ref() == Some(&Buffer) {
		true => {
			return Ok(false);
		},

		false => {},
	}

	fs::write(File, &Buffer)?;

	Ok(true)
}
