//! # Release::Bump: write one version into every manifest that states one
//!
//! ## Contract
//!
//! - `Fn(LandRoot, Target, Apply) -> Type<Vec<Struct>>`: reads the root
//!   `Cargo.toml` and every `[workspace] members` manifest that declares its
//!   own `package.version`, replaces the workspace and member versions with
//!   `Target`, writes only when `Apply` is true, and returns the members that
//!   declared a version with their previous version.
//! - `MUST` preserve comments, key order and whitespace outside the replaced
//!   version (mechanism: `toml_edit` document edit).
//! - `MUST NOT` write when `Apply` is false (mechanism: `if Apply` in `Fn`).
//! - `MUST` read and parse every manifest before the first write (mechanism:
//!   the pool builds `Pending` before any `Commit`).
//! - Refuses an unreadable or unparseable manifest, and a `[workspace]` or
//!   `[workspace.package]` that is not a table (mechanism: `Enum::Manifest`).
//! - Does not edit a member that inherits the workspace version or declares no
//!   `package.version`, and omits it from the returned list (mechanism:
//!   `Stamped` returning `None`).
//!
//! ## Limits
//!
//! - Does not derive a version; `Target` is the caller's.
//! - Does not walk directories; members come from the root's `[workspace]
//!   members`.
//! - Does not report whether the root file changed; `Commit`'s bool is
//!   discarded.
//!
//! Because: a re-serialised document would reorder and reformat comments and
//! keys a person chose, so one value is replaced in place.
//!
//! Implementation detail: `Manifest`, `Version` and `Name` are the three
//! constants the scanner reads, and `Read`, `Parse`, `Members`, `Rooted`,
//! `Stamped`, `Named` and `Commit` are the seven steps of that one operation.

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

/// The manifest file name (`Cargo.toml`).
const Manifest:&str = "Cargo.toml";

/// The key a package declares its own version under.
const Version:&str = "version";

/// The key a package declares its own name under.
const Name:&str = "name";

/// Read every manifest that states a version, and write the new one.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a manifest cannot be read, parsed, or edited.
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

			let Current = M!(Take_Some_Or(
				Stamped(&mut Next, Target),

				Current,

				return Ok(None)
			));

			let Title = M!(Take_Some_Or(Named(&Next), Title, Each.clone()));

			Ok(Some((
				At.clone(),

				Text,

				Next,

				Struct { Name:Title, Path:At, Version:Current },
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
