//! # Inventory::Manifest: every crate and package, with its identity
//!
//! ## Contract
//!
//! - `Fn(LandRoot, &Policy::Struct) -> Type<()>`: discovers manifests through
//!   `Policy::Scope::Discover`, reads Cargo `package`, Python `project` and NPM
//!   `name`/`version`, and prints one row per manifest plus `total`.
//! - `MUST` use the policy's scope so the inventory sees the same manifests as
//!   the update pass.
//! - `MUST NOT` read dependency blocks; only the manifest's own identity keys.
//! - Refuses a manifest that cannot be read or parsed (mechanism: `Result` with
//!   `Enum::Manifest`), and a discovery error (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not invent a name or version; an undeclared value prints `-`.
//! - Cargo workspace inheritance is resolved only from the Land root's
//!   `workspace.package.version`; other inheritance forms are not resolved.
//! - Parallel row building preserves discovery order and reports the first
//!   error in that order (mechanism: `Runtime::Pool::Fn`).
//!
//! Implementation detail: `Identity`, `NPM`, `Field`, `Document`, `Found`,
//! `Key`, `Carried`, `Workspace`, `Word` and `Shown` are used by `Fn` alone.

use std::{fs, path::Path};

use toml_edit::{DocumentMut, Item, TableLike, Value};

use crate::{
	Manifest::Kind,
	Runtime::Error::{Enum, Result::Type},
};

/// Print every manifest the policy lets the pass see, with its identity.
///
/// # Errors
///
/// Returns the discovery error, and `Enum::Manifest` when a manifest cannot be
/// read or parsed; the pool reports the first such error in discovery order.
pub fn Fn(LandRoot:&Path, Resolved:&crate::Policy::Struct) -> Type<()> {

	let Found = crate::Policy::Scope::Discover::Fn(LandRoot, Resolved)?;

	let Inherited = Workspace(LandRoot);

	// Every manifest is one file read and one parse of its own, so the rows
	// are built on the pool and printed here in discovery order. A manifest
	// that cannot be read still fails the pass with the first error in that
	// order, which is the file a sequential pass would have named.
	let Rows =
		crate::Runtime::Pool::Fn(&Found, |Each:&crate::Manifest::Struct| {
			Identity(Each, Inherited.as_deref())
		})?;

	for Row in Rows {
		println!(
			"{}	{}	{}	{}",

			Word(&Row.Kind),

			Row.Path.display(),

			Shown(Row.Name.as_deref()),

			Shown(Row.Version.as_deref())
		);
	}

	println!("total	{}", Found.len());

	Ok(())
}

/// The row one manifest contributes to the inventory.
fn Identity(
	Target:&crate::Manifest::Struct,

	Inherited:Option<&str>,
) -> Type<crate::Inventory::Row::Struct> {

	let (Name, Version) = match Target.Kind {
		Kind::Enum::NPM => NPM(&Target.Path)?,

		Kind::Enum::Cargo => {
			let Document = Document(&Target.Path)?;

			(Key(&Document, "package", "name"), Carried(&Document, Inherited))
		},

		Kind::Enum::Python => {
			let Document = Document(&Target.Path)?;

			(
				Key(&Document, "project", "name"),

				Key(&Document, "project", "version"),
			)
		},
	};

	Ok(crate::Inventory::Row::Struct {
		Kind:Target.Kind,
		Name,
		Path:Target.Path.clone(),
		Version,
	})
}

/// The name and version one `package.json` declares.
fn NPM(At:&Path) -> Type<(Option<String>, Option<String>)> {

	let File = crate::Manifest::NPM::Fn(At)?;

	let File = M!(Take_Some_Or(File, Each, return Ok((None, None))));

	Ok((Field(&File.Data, "name"), Field(&File.Data, "version")))
}

/// One string field of a parsed JSON document.
fn Field(Data:&serde_json::Value, Name:&str) -> Option<String> {

	match Data.get(Name) {
		Some(serde_json::Value::String(Each)) => Some(Each.clone()),

		_ => None,
	}
}

/// Read one TOML manifest as a document.
fn Document(At:&Path) -> Type<DocumentMut> {

	let Text = fs::read_to_string(At).map_err(|Cause| {
		Enum::Manifest(format!("{}: {}", At.display(), Cause))
	})?;

	Text.parse::<DocumentMut>()
		.map_err(|Cause| Enum::Manifest(format!("{}: {}", At.display(), Cause)))
}

/// One table of a document, when it is a table.
fn Found<'A>(
	Document:&'A DocumentMut,

	Section:&str,
) -> Option<&'A dyn TableLike> {

	match Document.as_table().get(Section) {
		Some(Item::Table(Each)) => Some(Each),

		_ => None,
	}
}

/// One string value under one table of a document.
fn Key(Document:&DocumentMut, Section:&str, Name:&str) -> Option<String> {

	let Table = Found(Document, Section)?;

	match Table.get(Name) {
		Some(Item::Value(Value::String(Each))) => {
			Some(Each.value().to_string())
		},

		_ => None,
	}
}

/// The version a Cargo package declares, resolving the workspace form.
fn Carried(Document:&DocumentMut, Inherited:Option<&str>) -> Option<String> {

	let Package = Found(Document, "package")?;

	match Package.get("version") {
		Some(Item::Value(Value::String(Each))) => {
			Some(Each.value().to_string())
		},

		Some(Item::Value(Value::InlineTable(Each))) => {
			match Each.get("workspace") {
				Some(Value::Boolean(Flag)) => {
					match *Flag.value() {
						true => Inherited.map(str::to_string),

						false => None,
					}
				},

				_ => None,
			}
		},

		_ => None,
	}
}

/// The version the workspace root declares for its members.
fn Workspace(LandRoot:&Path) -> Option<String> {

	let Document = Document(&LandRoot.join("Cargo.toml")).ok()?;

	let Workspace = Found(&Document, "workspace")?;

	let Package = match Workspace.get("package") {
		Some(Item::Table(Each)) => Each,

		_ => return None,
	};

	match Package.get("version") {
		Some(Item::Value(Value::String(Each))) => {
			Some(Each.value().to_string())
		},

		_ => None,
	}
}

/// The word the table prints for one ecosystem.
fn Word(Kind:&Kind::Enum) -> &'static str {

	match Kind {
		Kind::Enum::Cargo => "cargo",

		Kind::Enum::NPM => "npm",

		Kind::Enum::Python => "python",
	}
}

/// The word the table prints for a value a manifest did not declare.
fn Shown(Value:Option<&str>) -> &str { M!(Take_Some_Or(Value, Each, "-")) }
