//! # Build::Edit::TOML: rename the product in `Cargo.toml`
//!
//! ## What this is
//!
//! Replaces the old product name wherever the manifest states it:
//! `package.name`, `package.default-run`, `lib.name`, and the first
//! `bin.name`.
//!
//! ## Why it exists
//!
//! Tauri derives the bundle's executable from the Cargo package name, so a
//! build that renamed the product must rename the manifest too or two
//! flavours collide on one binary path. `toml_edit` keeps the rest of the
//! document byte-identical, including comments and ordering.
//!
//! ## What it refuses
//!
//! - A blind write: the file is written only when a field matched.
//! - A partial rename: every listed section is checked.
//! - A renamed key: the section and field names are the shipped contract.

use std::{fs, path::Path};

use toml_edit::{
	DocumentMut as TOMLDocument,
	Item as TOMLItem,
	Value as TOMLValue,
};

use crate::{
	Build::Error::Enum,
	Runtime::Report,
};
use ::Report::Word;

/// Rename the product inside `Cargo.toml` and report whether it changed.
pub fn Fn(File:&Path, Old:&str, Current:&str) -> Result<bool, Enum> {
	let Data = fs::read_to_string(File)?;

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

	let mut Parsed:TOMLDocument = Data.parse()?;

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
			let Output = Parsed.to_string();

			fs::write(File, Output)?;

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
