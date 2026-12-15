//! # Release::Bump: write one version into every manifest that states one
//!
//! ## What this is
//!
//! The reader and the writer of a workspace release: read every manifest
//! that states a version, replace that one value in place, and write the
//! file only when the text actually changed.
//!
//! ## Why it exists
//!
//! A workspace release changes a version in the root manifest and in every
//! member that declares its own. The edit has to leave the rest of each file
//! alone: comments explain why a crate is pinned, keys sit in the order a
//! person chose, and a re-serialised document would reorder and reformat all
//! of it. So each manifest is read as a document, one value is replaced in
//! place, and the file is written only when the text actually changed.
//!
//! The member list is the root's own `[workspace] members`, because that is
//! the authoritative answer to which crates a release owns; a directory walk
//! would also find vendored forks the release must never touch.
//!
//! ## What it refuses
//!
//! - A round trip: `toml_edit` keeps comments, ordering and whitespace, so a
//!   write that changes one value leaves the rest of the file byte for byte.
//! - A guessed version: the version is the caller's, never one derived from the
//!   value a file holds now.
//! - A blind write: every manifest is read before the first one is written, so
//!   a file that cannot be parsed stops the run before anything changes.
//! - A silent inheritance: a member that inherits the workspace version is not
//!   edited, and it does not appear in the returned list.
//!
//! Implementation detail: `Manifest`, `Version` and `Name` are the three
//! keys the scanner reads, and `Read`, `Parse`, `Members`, `Rooted`,
//! `Stamped`, `Named` and `Commit` are the seven steps of that one
//! operation.

use std::{
	fs,
	path::{Path, PathBuf},
};

use toml_edit::{DocumentMut, Item, Table, Value, value};

use crate::{
	Release::Member::Struct,
	Runtime::{
		Error::{Enum, Result::Type},
		Pool,
	},
};

/// The file every manifest is declared in.
const Manifest:&str = "Cargo.toml";

/// The key a package declares its own version under.
const Version:&str = "version";

/// The key a package declares its own name under.
const Name:&str = "name";

/// Read every manifest that states a version, and write the new one.
pub fn Fn(LandRoot:&Path, Target:&str, Apply:bool) -> Type<Vec<Struct>> {
	let Root = LandRoot.join(Manifest);

	let Before = Read(&Root)?;

	let mut Document = Parse(&Before, &Root)?;

	Rooted(&mut Document, Target)?;

	let Listed = Members(&Document);

	// Every member manifest is its own read, parse and one-value edit, so the
	// scan runs on the pool and keeps the member order; the writes below stay
	// sequential and in the same order.
	let Pending:Vec<(PathBuf, String, DocumentMut, Struct)> = Pool::Fn(
		&Listed,
		|Each:&String| -> Type<Option<(PathBuf, String, DocumentMut, Struct)>> {
			let At = LandRoot.join(Each).join(Manifest);

			let Text = Read(&At)?;

			let mut Next = Parse(&Text, &At)?;

			let Current = match Stamped(&mut Next, Target) {
				Some(Current) => Current,

				None => return Ok(None),
			};

			let Title = match Named(&Next) {
				Some(Title) => Title,

				None => Each.clone(),
			};

			Ok(Some((
				At.clone(),
				Text,
				Next,
				Struct { Path:At, Name:Title, Version:Current },
			)))
		},
	)?
	.into_iter()
	.flatten()
	.collect();

	if Apply {
		Commit(&Root, &Before, &Document)?;

		for (At, Text, Next, _) in &Pending {
			Commit(At, Text, Next)?;
		}
	}

	let mut Found:Vec<Struct> = Vec::new();

	for (_, _, _, Each) in Pending {
		Found.push(Each);
	}

	Ok(Found)
}

/// Read one manifest as text.
fn Read(At:&Path) -> Type<String> {
	fs::read_to_string(At)
		.map_err(|Cause| Enum::Manifest(format!("{}: {}", At.display(), Cause)))
}

/// Parse one manifest as a document that keeps its comments and order.
fn Parse(Text:&str, At:&Path) -> Type<DocumentMut> {
	Text.parse::<DocumentMut>()
		.map_err(|Cause| Enum::Manifest(format!("{}: {}", At.display(), Cause)))
}

/// The member directories the root declares, in the order it declares them.
fn Members(Document:&DocumentMut) -> Vec<String> {
	let Workspace = match Document.as_table().get("workspace") {
		Some(Item::Table(Each)) => Each,

		_ => return Vec::new(),
	};

	let Listed = match Workspace.get("members") {
		Some(Item::Value(Value::Array(Each))) => Each,

		_ => return Vec::new(),
	};

	let mut Found:Vec<String> = Vec::new();

	for Each in Listed.iter() {
		match Each.as_str() {
			Some(Matched) => Found.push(Matched.to_string()),

			None => {},
		}
	}

	Found
}

/// Stamp the workspace version, creating the table when the root has none.
fn Rooted(Document:&mut DocumentMut, Target:&str) -> Type<()> {
	let Root = Document.as_table_mut();

	if !Root.contains_key("workspace") {
		Root.insert("workspace", Item::Table(Table::new()));
	}

	let Workspace = match Root.get_mut("workspace") {
		Some(Item::Table(Each)) => Each,

		_ => {
			return Err(Enum::Manifest(
				"[workspace] is not a table".to_string(),
			));
		},
	};

	if !Workspace.contains_key("package") {
		Workspace.insert("package", Item::Table(Table::new()));
	}

	let Package = match Workspace.get_mut("package") {
		Some(Item::Table(Each)) => Each,

		_ => {
			return Err(Enum::Manifest(
				"[workspace.package] is not a table".to_string(),
			));
		},
	};

	Package.insert(Version, value(Target));

	Ok(())
}

/// Replace the version a member declares, or none when it declares none.
fn Stamped(Document:&mut DocumentMut, Target:&str) -> Option<String> {
	let Package = match Document.as_table_mut().get_mut("package") {
		Some(Item::Table(Each)) => Each,

		_ => return None,
	};

	let Current = match Package.get(Version) {
		Some(Item::Value(Value::String(Each))) => Each.value().to_string(),

		_ => return None,
	};

	Package.insert(Version, value(Target));

	Some(Current)
}

/// The name a member declares, or none when it declares none.
fn Named(Document:&DocumentMut) -> Option<String> {
	let Package = match Document.as_table().get("package") {
		Some(Item::Table(Each)) => Each,

		_ => return None,
	};

	match Package.get(Name) {
		Some(Item::Value(Value::String(Each))) => {
			Some(Each.value().to_string())
		},

		_ => None,
	}
}

/// Write the document back, and report whether the text changed.
fn Commit(At:&Path, Before:&str, Document:&DocumentMut) -> Type<bool> {
	let Next = Document.to_string();

	if Next == Before {
		return Ok(false);
	}

	fs::write(At, Next).map_err(|Cause| {
		Enum::Manifest(format!("{}: {}", At.display(), Cause))
	})?;

	Ok(true)
}
