//=============================================================================//
// File Path: Element/Maintain/Source/Function/List/Manifests.rs
//=============================================================================//
// Module: Manifests
//
// Brief Description: Every crate and package, with its name and version.
//
// WHY THIS EXISTS:
// ================
//
// The inventory joins two answers that already exist: discovery says which
// manifests the policy lets the pass see, and each manifest says what it
// calls itself. Reading the two keys a package declares about itself is the
// whole job, so a maintainer reads the tree's names and versions without
// opening a file, and the count printed below the table is the table.
//
// WHAT IT REFUSES:
// ================
//
// - A second walk: the manifests come from `Scope`, so the inventory sees
//   exactly what the update pass sees.
// - A second scanner: dependency entries belong to `Manifest`; this reads
//   only `package` and `project`, never a dependency block.
// - An invented name: a manifest that declares none carries none, and the
//   row prints a dash.
// - A write: the inventory reads and prints.
//=============================================================================//

use std::{fs, path::Path};

use toml_edit::{DocumentMut, Item, TableLike, Value};

use crate::Interface::{
	Error::{Error, Result},
	List::ListRow::ListRow,
	Manifest::{Kind::Kind, Manifest::Manifest},
	Policy::Policy,
};

/// Print every manifest the policy lets the pass see, with its identity.
pub fn Fn(LandRoot:&Path, Resolved:&Policy) -> Result<()> {
	let Found = crate::Function::Scope::Fn(LandRoot, Resolved)?;
	let Inherited = Workspace(LandRoot);

	for Each in &Found {
		let Row = Identity(Each, Inherited.as_deref())?;

		println!(
			"{}\t{}\t{}\t{}",
			Word(&Row.Kind),
			Row.Path.display(),
			Shown(Row.Name.as_deref()),
			Shown(Row.Version.as_deref())
		);
	}

	println!("total\t{}", Found.len());

	Ok(())
}

/// The row one manifest contributes to the inventory.
fn Identity(
	Target:&Manifest,
	Inherited:Option<&str>,
) -> Result<ListRow> {
	let (Name, Version) = match Target.Kind {
		Kind::NPM => NPM(&Target.Path)?,

		Kind::Cargo => {
			let Document = Document(&Target.Path)?;

			(
				Key(&Document, "package", "name"),
				Carried(&Document, Inherited),
			)
		}

		Kind::Python => {
			let Document = Document(&Target.Path)?;

			(
				Key(&Document, "project", "name"),
				Key(&Document, "project", "version"),
			)
		}
	};

	Ok(ListRow {
		Kind: Target.Kind,
		Path: Target.Path.clone(),
		Name,
		Version,
	})
}

/// The name and version one `package.json` declares.
fn NPM(At:&Path) -> Result<(Option<String>, Option<String>)> {
	let File = crate::Function::Manifest::NPM::Read(At)?;

	let File = match File {
		Some(Each) => Each,

		None => return Ok((None, None)),
	};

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
fn Document(At:&Path) -> Result<DocumentMut> {
	let Text = fs::read_to_string(At).map_err(|Cause| {
		Error::Manifest(format!("{}: {}", At.display(), Cause))
	})?;

	Text.parse::<DocumentMut>().map_err(|Cause| {
		Error::Manifest(format!("{}: {}", At.display(), Cause))
	})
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
fn Key(
	Document:&DocumentMut,
	Section:&str,
	Name:&str,
) -> Option<String> {
	let Table = Found(Document, Section)?;

	match Table.get(Name) {
		Some(Item::Value(Value::String(Each))) => {
			Some(Each.value().to_string())
		}

		_ => None,
	}
}

/// The version a Cargo package declares, resolving the workspace form.
fn Carried(Document:&DocumentMut, Inherited:Option<&str>) -> Option<String> {
	let Package = Found(Document, "package")?;

	match Package.get("version") {
		Some(Item::Value(Value::String(Each))) => {
			Some(Each.value().to_string())
		}

		Some(Item::Value(Value::InlineTable(Each))) => {
			match Each.get("workspace") {
				Some(Value::Boolean(Flag)) => match *Flag.value() {
					true => Inherited.map(str::to_string),

					false => None,
				},

				_ => None,
			}
		}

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
		}

		_ => None,
	}
}

/// The word the table prints for one ecosystem.
fn Word(Kind:&Kind) -> &'static str {
	match Kind {
		Kind::Cargo => "cargo",

		Kind::NPM => "npm",

		Kind::Python => "python",
	}
}

/// The word the table prints for a value a manifest did not declare.
fn Shown(Value:Option<&str>) -> &str {
	match Value {
		Some(Each) => Each,

		None => "-",
	}
}
