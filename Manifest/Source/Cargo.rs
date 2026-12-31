//! # Manifest::Cargo: scan and rewrite the entries of a `Cargo.toml`
//!
//! ## Contract
//!
//! - `Fn(At) -> Type<File::Struct>`: read a `Cargo.toml` into its lines and
//!   dependency entries, tracking `[section]` headers and inline-table brace
//!   depth.
//! - `MUST` recognise dependency sections (`workspace.dependencies`,
//!   `dependencies`, `dev-dependencies`, `build-dependencies`,
//!   `patch.crates-io`, `target.*` and `*.dependencies` variants) and both
//!   string and inline-table `version` spellings.
//! - `MUST NOT` parse TOML as a whole, reorder or reformat the file.
//! - `MUST NOT` read a line inside an open inline table as a declaration.
//! - Refuses a line whose value names no version: skipped, not guessed
//!   (mechanism: `Scan::Value::Fn` `Option` match).
//!
//! ## Limits
//!
//! - Does not interpret a table it does not understand; unknown sections are
//!   skipped.
//! - Does not record a version on a continuation line of a multi-line table, so
//!   `SetVersion` refuses that entry.
//!
//! Because: a hand-kept manifest's comments, key order and multi-line tables
//! must survive a version bump.
//!
//! Implementation detail: `Scan::Sections::Const`, `Scan::Quote::Const`,
//! `Scan::Header::Fn`, `Scan::Dependency::Fn`, `Scan::Braces::Fn`,
//! `Scan::Split::Fn`, `Scan::Key::Fn`, `Scan::Value::Fn`, `Scan::Quoted::Fn`
//! and `Scan::Inline::Fn` are used by `Fn` alone.

pub mod Entry;

pub mod File;

pub mod SetVersion;

pub mod Text;

pub mod Write;

pub mod Scan;

/// Read one `Cargo.toml` into its lines and the entries they declare.
///
/// # Errors
///
/// Returns `Enum::Manifest` carrying the path when the file cannot be read.
pub fn Fn(At:&Path) -> ErrorResultType<File::CargoFile> {
	let Text = Hosted::Scan::File::Text(At).map_err(|Cause| {
		RuntimeErrorEnum::Manifest(format!("{}: {}", At.display(), Cause))
	})?;

	let Lines:Vec<String> =
		Text.split('\n').map(|Line| Line.to_string()).collect();

	let mut Entries:Vec<Entry::CargoEntryRow> = Vec::new();

	let mut Section = String::new();

	let mut Open = 0i32;

	for (Index, Line) in Lines.iter().enumerate() {
		let Trimmed = Line.trim();

		if Open > 0 {
			Open = (Open + crate::Cargo::Scan::Braces::Fn(Trimmed))
				.max(0);

			continue;
		}

		match crate::Cargo::Scan::Header::Fn(Trimmed) {
			Some(Name) => {
				Section = Name;

				continue;
			},

			None => {},
		}

		if !crate::Cargo::Scan::Dependency::Fn(&Section)
			|| Trimmed.starts_with('#')
		{
			continue;
		}

		let Some((Name, Rest)) =
			crate::Cargo::Scan::Split::Fn(Trimmed)
		else {
			continue;
		};

		match crate::Cargo::Scan::Value::Fn(Rest) {
			Some((Version, Exact)) => {
				Entries.push(Entry::CargoEntryRow {
					Exact,
					Line:Index,
					Name:Name.to_string(),
					Section:Section.clone(),
					Version:Some(Version),
				})
			},

			None => {},
		}

		Open = crate::Cargo::Scan::Braces::Fn(Rest).max(0);
	}

	Ok(File::CargoFile { Entries, Lines, Path:At.to_path_buf() })
}

use std::path::Path;

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};
