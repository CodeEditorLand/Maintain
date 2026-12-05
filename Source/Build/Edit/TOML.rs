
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

use log::{debug, info, warn};
use toml_edit::{
	DocumentMut as TomlDocument,
	Item as TomlItem,
	Value as TomlValue,
};

use crate::Build::Error::Enum;

/// Rename the product inside `Cargo.toml` and report whether it changed.
pub fn Fn(File:&Path, Old:&str, Current:&str) -> Result<bool, Enum> {
	debug!(
		target: "Build::Toml",
		"Attempting to modify TOML file: {}",
		File.display()
	);

	let Data = fs::read_to_string(File)?;

	match Old == Current {
		true => {
			info!(
				target: "Build::Toml",
				concat!(
					"Old name '{}' is the same as current name '{}'. ",
					"No changes needed for {}."
				),
				Old,
				Current,
				File.display()
			);

			return Ok(false);
		}

		false => {}
	}

	debug!(
		target: "Build::Toml",
		"Old name: '{}', Current name: '{}'",
		Old,
		Current
	);

	let mut Parsed:TomlDocument = Data.parse()?;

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
							*NameItem =
								TomlItem::Value(TomlValue::String(
									toml_edit::Formatted::new(
										Current.to_string(),
									),
								));

							PackageChange = true;

							debug!(
								target: "Build::Toml",
								"Changed package.name"
							);
						}

						false => {}
					}
				}

				None => {}
			}

			match PackageTable.get_mut("default-run") {
				Some(RunItem) => {
					match RunItem.as_str() == Some(Old) {
						true => {
							*RunItem =
								TomlItem::Value(TomlValue::String(
									toml_edit::Formatted::new(
										Current.to_string(),
									),
								));

							DefaultChange = true;

							debug!(
								target: "Build::Toml",
								"Changed package.default-run"
							);
						}

						false => {}
					}
				}

				None => {}
			}
		}

		None => {}
	}

	// Update lib.name.
	match Parsed.get_mut("lib").and_then(|Item| Item.as_table_mut()) {
		Some(LibraryTable) => {
			match LibraryTable.get_mut("name") {
				Some(NameItem) => {
					match NameItem.as_str() == Some(Old) {
						true => {
							*NameItem =
								TomlItem::Value(TomlValue::String(
									toml_edit::Formatted::new(
										Current.to_string(),
									),
								));

							LibraryChange = true;

							debug!(
								target: "Build::Toml",
								"Changed lib.name"
							);
						}

						false => {}
					}
				}

				None => {}
			}
		}

		None => {}
	}

	// Update bin.name (first occurrence).
	match Parsed
		.get_mut("bin")
		.and_then(|Item| Item.as_array_of_tables_mut())
	{
		Some(BinArray) => {
			for Table in BinArray.iter_mut() {
				match Table.get_mut("name") {
					Some(NameItem) => {
						match NameItem.as_str() == Some(Old) {
							true => {
								*NameItem =
									TomlItem::Value(TomlValue::String(
										toml_edit::Formatted::new(
											Current.to_string(),
										),
									));

								BinaryChange = true;

								debug!(
									target: "Build::Toml",
									"Changed a bin.name entry to '{}'",
									Current
								);

								break;
							}

							false => {}
						}
					}

					None => {}
				}
			}
		}

		None => {}
	}

	match PackageChange || LibraryChange || BinaryChange || DefaultChange {
		true => {
			let Output = Parsed.to_string();

			fs::write(File, Output)?;

			let mut ModifiedItems = Vec::new();

			match PackageChange {
				true => {
					ModifiedItems.push("package.name");
				}

				false => {}
			}

			match DefaultChange {
				true => {
					ModifiedItems.push("package.default-run");
				}

				false => {}
			}

			match LibraryChange {
				true => {
					ModifiedItems.push("lib.name");
				}

				false => {}
			}

			match BinaryChange {
				true => {
					ModifiedItems.push("bin.name");
				}

				false => {}
			}

			info!(
				target: "Build::Toml",
				"Temporarily changed {} in {} to: {}",
				ModifiedItems.join(", "),
				File.display(),
				Current
			);

			Ok(true)
		}

		false => {
			warn!(
				target: "Build::Toml",
				concat!(
					"Name '{}' not found in relevant sections of {}. ",
					"No changes made to file."
				),
				Old,
				File.display()
			);

			Ok(false)
		},
	}
}
