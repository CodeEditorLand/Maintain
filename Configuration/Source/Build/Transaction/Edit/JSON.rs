//! # Build::Transaction::Edit::JSON: rewrite the Tauri configuration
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
) -> Result<bool, BuildError> {

	let mut Parsed:JSONValue =
		if File.extension().and_then(|s| s.to_str()) == Some("json5") {
			let Data = fs::read_to_string(File)?;

			json5::from_str(&Data)?
		} else {
			let Handle = std::fs::File::open(File)?;

			serde_json::from_reader(std::io::BufReader::new(Handle))?
		};

	let mut Modified = false;

	let Root = Parsed.as_object_mut().ok_or_else(|| {
		BuildError::IO(std::io::Error::new(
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
					BuildError::IO(std::io::Error::new(
						std::io::ErrorKind::InvalidData,

						"JSON bundle is not an object",
					))
				})?;

			let Bins = Bundle
				.entry("externalBin")
				.or_insert_with(|| JSONValue::Array(Default::default()))
				.as_array_mut()
				.ok_or_else(|| {
					BuildError::IO(std::io::Error::new(
						std::io::ErrorKind::InvalidData,

						"JSON bundle.externalBin is not an array",
					))
				})?;

			match Bins.iter().any(|Entry| Entry.as_str() == Some(Where)) {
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
			let Encoded = Tabular::Record::JSON::Encode::Tabbed::Fn(&Parsed)
				.map_err(|Cause| BuildError::IO(std::io::Error::other(Cause)))?;

			Hosted::File::WriteChanged::Fn(File, &Encoded)
				.map_err(std::io::Error::other)?;

			let _ = Hosted::Scan::Cache::Invalidate_Any(File);

			Report::Detail(
				Word::Changed,

				&[&format!("Dynamically configured {}", File.display())],
			);
		},

		false => {},
	}

	Ok(Modified)
}

#[cfg(test)]
mod Tests {
	use super::Fn;

	#[test]
	fn rewrites_large_json_document_preserving_other_fields() {
		let Root = std::env::temp_dir().join(format!(
			"land-edit-json-{}",

			std::process::id()
		));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("temp root");

		let File = Root.join("tauri.conf.json");

		let Padding = "x".repeat(200_000);

		let Input = format!(
			"{{\"version\":\"0\",\"productName\":\"Old\",\"identifier\":\"old\",\"pad\":\"{Padding}\"}}"
		);

		std::fs::write(&File, Input).expect("config write");

		assert!(matches!(
			Fn(&File, "New", "new.id", "1.0.0", None),

			Ok(true)
		));

		let Parsed:serde_json::Value = serde_json::from_str(
			&std::fs::read_to_string(&File).expect("read config"),
		)
		.expect("parse config");

		assert_eq!(Parsed["version"].as_str(), Some("1.0.0"));

		assert_eq!(Parsed["productName"].as_str(), Some("New"));

		assert_eq!(Parsed["identifier"].as_str(), Some("new.id"));

		assert_eq!(Parsed["pad"].as_str().map(str::len), Some(200_000));

		let _ = std::fs::remove_dir_all(&Root);
	}
}

pub mod DedupeJSON;

use std::{
	fs,
	path::Path,
};

use serde_json::Value as JSONValue;

use Evidential::Record::Word::Enum::RecordWord as Word;

use ::Runtime::Report;

use ::BuildError::BuildError;

use crate::Build::{
	Transaction::Edit::JSON::DedupeJSON::Fn as DedupeJSON,
};
