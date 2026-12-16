//! # Build::Edit::JSON: rewrite the Tauri configuration
//!
//! ## What this is
//!
//! Sets `version`, `productName` and `identifier` in a `tauri.conf.json` or
//! `tauri.conf.json5` document, appends the sidecar path to
//! `bundle.externalBin` when one is given, and removes duplicate array
//! entries anywhere in the document.
//!
//! ## Why it exists
//!
//! Tauri reads the product name and identifier from this file at bundle
//! time, so a build that renamed the product must rewrite them or ship the
//! previous name. JSON5 is accepted because the shipped file may carry
//! comments.
//!
//! ## What it refuses
//!
//! - A blind write: the file is written only when a value changed.
//! - A duplicate: every array is deduped, first occurrence winning.
//! - A renamed key: the document keys are the shipped contract.
//!
//! Implementation detail: `DedupeJSON` is the recursive array dedupe `Fn`
//! calls once over the parsed document.

use std::{fs, path::Path};

use serde::Serialize;
use serde_json::Value as JSONValue;

use crate::{
	Build::Error::Enum,
	Runtime::Report::{self, Word},
};

/// Rewrite the Tauri configuration and report whether it changed.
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
	if Root.get("version").and_then(JSONValue::as_str) != Some(Version) {
		Root.insert(
			"version".to_string(),
			JSONValue::String(Version.to_string()),
		);

		Modified = true;
	}

	// Update productName.
	if Root.get("productName").and_then(JSONValue::as_str) != Some(Product) {
		Root.insert(
			"productName".to_string(),
			JSONValue::String(Product.to_string()),
		);

		Modified = true;
	}

	// Update identifier.
	if Root.get("identifier").and_then(JSONValue::as_str) != Some(ID) {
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
