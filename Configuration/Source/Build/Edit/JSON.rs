//! # Build::Edit::JSON: rewrite the Tauri configuration
//!
//! ## Contract
//!
//! - `Fn(&Path, &str, &str, &str, Option<&str>) -> Result<bool, Enum>`: sets
//!   `version`, `productName` and `identifier`, appends the sidecar path to
//!   `bundle.externalBin` when absent, dedupes every array, and writes only
//!   when a value changed.
//! - `MUST` parse with JSON5 for a `.json5` extension and JSON otherwise.
//! - `MUST` keep the first occurrence when deduping an array.
//! - Refuses a non-object root, non-object `bundle` or non-array
//!   `bundle.externalBin` (mechanism: `Result` with `Enum::IO`).
//! - Refuses read, parse, serialise and UTF-8 errors (mechanism: `Result` via
//!   `?` into `Enum`).
//!
//! ## Limits
//!
//! - Does not preserve JSON5 comments or original formatting; a changed file is
//!   rewritten as tab-indented JSON.
//! - Does not write when no value, sidecar entry or duplicate changed.
//!
//! Implementation detail: `DedupeJSON` is the recursive array dedupe `Fn`
//! calls once over the parsed document.

use std::{fs, path::Path};

use serde::Serialize;

use serde_json::Value as JSONValue;

use Evidential::Word;

use crate::{Build::Error::Enum, Runtime::Report};

/// Rewrite the Tauri configuration and report whether it changed.
///
/// # Errors
///
/// Returns `Enum::IO` when the root is not an object or `bundle`/
/// `bundle.externalBin` has the wrong shape, and an `Enum` conversion when the
/// file cannot be read, parsed, serialised or written.
pub fn Fn(
	File:&Path,

	Product:&str,

	ID:&str,

	Version:&str,

	SidecarPath:Option<&str>,
) -> Result<bool, Enum> {

	let Data = fs::read_to_string(File)?;

	let mut Parsed:JSONValue =
		if File.extension().and_then(|s| s.to_str()) == Some("json5") {
			json5::from_str(&Data)?
		} else {
			serde_json::from_str(&Data)?
		};

	let mut Modified = false;

	let Root = Parsed.as_object_mut().ok_or_else(|| {
		Enum::IO(std::io::Error::new(
			std::io::ErrorKind::InvalidData,

			"JSON root is not an object",
		))
	})?;

	// Update version.
	if M!(Root |> Key("version") |> Texted) != Some(Version) {
		Root.insert(
			"version".to_string(),

			JSONValue::String(Version.to_string()),
		);

		Modified = true;
	}

	// Update productName.
	if M!(Root |> Key("productName") |> Texted) != Some(Product) {
		Root.insert(
			"productName".to_string(),

			JSONValue::String(Product.to_string()),
		);

		Modified = true;
	}

	// Update identifier.
	if M!(Root |> Key("identifier") |> Texted) != Some(ID) {
		Root.insert(
			"identifier".to_string(),

			JSONValue::String(ID.to_string()),
		);

		Modified = true;
	}

	// Add the sidecar path if provided (only when not already present).
	match SidecarPath {
		Some(Where) => {
			let Bundle = Root
				.entry("bundle")
				.or_insert_with(|| JSONValue::Object(Default::default()))
				.as_object_mut()
				.ok_or_else(|| {
					Enum::IO(std::io::Error::new(
						std::io::ErrorKind::InvalidData,

						"JSON bundle is not an object",
					))
				})?;

			let Bins = Bundle
				.entry("externalBin")
				.or_insert_with(|| JSONValue::Array(Default::default()))
				.as_array_mut()
				.ok_or_else(|| {
					Enum::IO(std::io::Error::new(
						std::io::ErrorKind::InvalidData,

						"JSON bundle.externalBin is not an array",
					))
				})?;

			let AlreadyPresent =
				Bins.iter().any(|Entry| Entry.as_str() == Some(Where));

			match AlreadyPresent {
				true => {},

				false => {
					Bins.push(JSONValue::String(Where.to_string()));

					Modified = true;
				},
			}
		},

		None => {},
	}

	// Dedupe every array in the document. Order is preserved (first
	// occurrence wins), which catches duplicates introduced upstream as well
	// as anything left over from a prior run.
	match DedupeJSON(&mut Parsed) {
		true => {
			Modified = true;
		},

		false => {},
	}

	// Write the file if any change was made.
	match Modified {
		true => {
			let mut Buffer = Vec::new();

			let Formatter =
				serde_json::ser::PrettyFormatter::with_indent(b"\t");

			let mut Serializer =
				serde_json::Serializer::with_formatter(&mut Buffer, Formatter);

			Parsed.serialize(&mut Serializer)?;

			fs::write(File, String::from_utf8(Buffer)?)?;

			Report::Detail(
				Word::Changed,

				&[&format!("Dynamically configured {}", File.display())],
			);
		},

		false => {},
	}

	Ok(Modified)
}

/// Remove duplicate array entries anywhere in a JSON tree.
fn DedupeJSON(Value:&mut JSONValue) -> bool {

	match Value {
		JSONValue::Array(Items) => {
			let mut Changed = false;

			for Item in Items.iter_mut() {
				match DedupeJSON(Item) {
					true => {
						Changed = true;
					},

					false => {},
				}
			}

			let mut Seen:Vec<JSONValue> = Vec::with_capacity(Items.len());

			let mut Index = 0;

			while Index < Items.len() {
				match Seen.iter().any(|Existing| Existing == &Items[Index]) {
					true => {
						Items.remove(Index);

						Changed = true;
					},

					false => {
						Seen.push(Items[Index].clone());

						Index += 1;
					},
				}
			}

			Changed
		},

		JSONValue::Object(Map) => {
			let mut Changed = false;

			for (_Key, Child) in Map.iter_mut() {
				match DedupeJSON(Child) {
					true => {
						Changed = true;
					},

					false => {},
				}
			}

			Changed
		},

		_ => false,
	}
}
