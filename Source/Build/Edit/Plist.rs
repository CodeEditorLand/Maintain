//! # Build::Edit::Plist: inject `LSEnvironment` into `Info.plist`
//!
//! ## What this is
//!
//! Parses the Apple property list a Tauri bundle uses as its template,
//! replaces its `LSEnvironment` dictionary with the given variables, and
//! writes it back as canonical XML with tab indentation.
//!
//! ## Why it exists
//!
//! A bundled `.app` launched from Finder inherits no shell environment.
//! LaunchServices injects whatever `LSEnvironment` names before the
//! executable starts, which is what makes the dev-control variables
//! available without a wrapper script.
//!
//! ## What it refuses
//!
//! - A blind write: the bytes are compared before the file is replaced.
//! - A string edit: the document is parsed, so nesting cannot drift.
//! - A duplicate block: the dictionary is replaced, never appended.
//!
//! Implementation detail: `BuildEnvironmentDict` and `WritePlist` are the two
//! steps `Fn` performs, and no other definition calls them.

use std::{collections::BTreeMap, fs, path::Path};

use log::{debug, info};
use plist::{Dictionary, Value, XmlWriteOptions};

use crate::Build::Error::Enum;

/// Replace `LSEnvironment` in an `Info.plist` and report whether it changed.
pub fn Fn(
	File:&Path,

	EnvironmentVariables:&BTreeMap<String, String>,
) -> Result<bool, Enum> {
	debug!(
		target: "Build::Plist",

		"Attempting to modify plist: {}",

		File.display()
	);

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
					debug!(
						target: "Build::Plist",

						"LSEnvironment already up-to-date in {}",

						File.display()
					);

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
			info!(
				target: "Build::Plist",

				"Updated LSEnvironment in {}",

				File.display()
			);
		},

		false => {},
	}

	Ok(Written)
}

/// Build a plist dictionary from environment variable pairs.
fn BuildEnvironmentDict(
	EnvironmentVariables:&BTreeMap<String, String>,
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
