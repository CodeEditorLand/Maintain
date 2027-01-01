//! # Build::Transaction::Edit::TOML: rename the product in `Cargo.toml`
//!
//! ## Contract
//!
//! - `Fn(&Path, &str, &str) -> Result<bool, Enum>`: replaces the old product
//!   name in `package.name`, `package.default-run`, `lib.name` and the first
//!   matching `bin.name`, and writes only when a field matched.
//! - `MUST` leave the rest of the document byte-identical, including comments
//!   and ordering (`toml_edit`).
//! - Refuses a manifest whose TOML cannot parse (mechanism: `Result` via `?`
//!   into `Enum`).
//!
//! ## Limits
//!
//! - Does not write when old equals current or when no listed field matches the
//!   old name; a missing name is only reported as a warning.
//! - Does not rename occurrences outside the listed sections.
//!
//! Because: `toml_edit` preserves the untouched document byte-for-byte.

/// Rename the product inside `Cargo.toml` and report whether it changed.
///
/// # Errors
///
/// Returns an `Enum` conversion when the file cannot be read or written or the
/// TOML cannot be parsed.
pub fn Fn(File:&Path, Old:&str, Current:&str) -> Result<bool, BuildError> {

	let Data = Hosted::Scan::File::Text(File)?;

	match Old == Current {
		true => {
			Report::Detail(
				Word::Note,

				&[&format!(
					"Old name '{}' is the same as current name '{}'. No \
					 changes needed for {}.",
					Old,

					Current,

					File.display()
				)],
			);

			return Ok(false);
		},

		false => {},
	}

	let mut Parsed:TOMLDocument = (&*Data).parse()?;

	let mut PackageChange = false;

	let mut LibraryChange = false;

	let mut BinaryChange = false;

	let mut DefaultChange = false;

	// Update package.name and package.default-run.
	match Parsed.get_mut("package").and_then(|Item| Item.as_table_mut()) {
		Some(PackageTable) => {
			match PackageTable.get_mut("name") {
				Some(NameItem) => {
					match NameItem.as_str() == Some(Old) {
						true => {
							*NameItem = TOMLItem::Value(TOMLValue::String(
								toml_edit::Formatted::new(Current.to_string()),
							));

							PackageChange = true;
						},

						false => {},
					}
				},

				None => {},
			}

			match PackageTable.get_mut("default-run") {
				Some(RunItem) => {
					match RunItem.as_str() == Some(Old) {
						true => {
							*RunItem = TOMLItem::Value(TOMLValue::String(
								toml_edit::Formatted::new(Current.to_string()),
							));

							DefaultChange = true;
						},

						false => {},
					}
				},

				None => {},
			}
		},

		None => {},
	}

	// Update lib.name.
	match Parsed.get_mut("lib").and_then(|Item| Item.as_table_mut()) {
		Some(LibraryTable) => {
			match LibraryTable.get_mut("name") {
				Some(NameItem) => {
					match NameItem.as_str() == Some(Old) {
						true => {
							*NameItem = TOMLItem::Value(TOMLValue::String(
								toml_edit::Formatted::new(Current.to_string()),
							));

							LibraryChange = true;
						},

						false => {},
					}
				},

				None => {},
			}
		},

		None => {},
	}

	// Update bin.name (first occurrence).
	match Parsed.get_mut("bin").and_then(|Item| Item.as_array_of_tables_mut()) {
		Some(BinArray) => {
			for Table in BinArray.iter_mut() {
				match Table.get_mut("name") {
					Some(NameItem) => {
						match NameItem.as_str() == Some(Old) {
							true => {
								*NameItem = TOMLItem::Value(TOMLValue::String(
									toml_edit::Formatted::new(
										Current.to_string(),
									),
								));

								BinaryChange = true;

								break;
							},

							false => {},
						}
					},

					None => {},
				}
			}
		},

		None => {},
	}

	match PackageChange || LibraryChange || BinaryChange || DefaultChange {
		true => {
			Hosted::File::WriteChanged::Fn(File, &Parsed.to_string())
				.map_err(std::io::Error::other)?;

			let _ = Hosted::Scan::Cache::Invalidate_Any(File);

			let mut ModifiedItems = Vec::new();

			match PackageChange {
				true => {
					ModifiedItems.push("package.name");
				},

				false => {},
			}

			match DefaultChange {
				true => {
					ModifiedItems.push("package.default-run");
				},

				false => {},
			}

			match LibraryChange {
				true => {
					ModifiedItems.push("lib.name");
				},

				false => {},
			}

			match BinaryChange {
				true => {
					ModifiedItems.push("bin.name");
				},

				false => {},
			}

			Report::Detail(
				Word::Changed,

				&[&format!(
					"Temporarily changed {} in {} to: {}",

					ModifiedItems.join(", "),

					File.display(),

					Current
				)],
			);

			Ok(true)
		},

		false => {
			Report::Warn(
				&File.display().to_string(),

				Word::Warn,

				&format!(
					"Name '{}' not found in relevant sections. No changes \
					 made to file.",
					Old
				),
			);

			Ok(false)
		},
	}
}

use std::{
	path::Path,
};

use toml_edit::{
	DocumentMut as TOMLDocument,
	Item as TOMLItem,
	Value as TOMLValue,
};

use Evidential::Record::Word::Enum::RecordWord as Word;

use ::Runtime::Report;

use ::BuildError::BuildError;
