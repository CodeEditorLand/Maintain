//! # Census: counts over the Land Rust tree
//!
//! ## What this is
//!
//! A read-only walk over a tree that counts Rust source files, their lines,
//! `#[test]` functions and the panic-prone tokens `.unwrap(`, `.expect(` and
//! `panic!(`.
//!
//! ## Why it exists
//!
//! Centralisation claims are numbers: how many files, lines, tests and
//! panic-prone sites exist before and after a slice. One function produces
//! those numbers so the report is reproducible.
//!
//! ## What it refuses
//!
//! - A write: the walk only reads.
//! - Generated and dependency trees: `Target`, `node_modules` and `.git` are
//!   skipped.
//! - A hidden failure: a path that cannot be read is skipped rather than
//!   counted as empty.

use std::{fs, path::Path};

/// The counts for one tree walk.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
	/// Number of `.rs` files read.
	pub Files:usize,

	/// Total lines across those files.
	pub Lines:usize,

	/// Number of `#[test]` markers.
	pub Tests:usize,

	/// Number of `.unwrap(` call sites.
	pub Unwraps:usize,

	/// Number of `.expect(` call sites.
	pub Expects:usize,

	/// Number of `panic!(` call sites.
	pub Panics:usize,

	/// Number of `unreachable!(` call sites.
	pub Unreachables:usize,

	/// Number of `todo!(` call sites.
	pub Todos:usize,

	/// Number of `unimplemented!(` call sites.
	pub Unimplementeds:usize,

	/// Number of raw `#[cfg(...land_cap...)]` attribute lines.
	pub Raw_Cfg:usize,

	/// Lines in `Configuration/Build.rs` scripts and their `Build/` modules.
	pub Build_Script_Lines:usize,

	/// Number of `Element_Assembly!` macro declarations.
	pub Element_Assemblies:usize,

	/// Number of material tuples inside Element assembly declarations.
	pub Materials:usize,
}

/// Count each crate below `Element/*` and `Shared/*` under `Root`.
pub fn By_Crate(Root:&Path) -> Result<Vec<(String, Report)>, String> {
	let mut Out:Vec<(String, Report)> = Vec::new();

	for Group in ["Element", "Shared"] {
		let Directory = Root.join(Group);

		if !Directory.is_dir() {
			continue;
		}

		let Entries = fs::read_dir(&Directory)
			.map_err(|Why| format!("cannot read `{}`: {Why}", Directory.display()))?;

		for Entry in Entries {
			let Entry = match Entry {
				Ok(Entry) => Entry,

				Err(_) => continue,
			};

			let Path = Entry.path();

			if !Path.is_dir() || !Path.join("Cargo.toml").is_file() {
				continue;
			}

			let Name = format!(
				"{Group}/{}",
				Entry.file_name().to_string_lossy()
			);

			Out.push((Name, Fn(&Path)?));
		}
	}

	Out.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	Ok(Out)
}

/// Count the Rust tree below `Root`.
pub fn Fn(Root:&Path) -> Result<Report, String> {
	if !Root.exists() {
		return Err(format!("census root `{}` does not exist", Root.display()));
	}

	let mut Out = Report::default();

	Walk(Root, &mut Out)?;

	Ok(Out)
}

fn Walk(Directory:&Path, Out:&mut Report) -> Result<(), String> {
	let Entries = fs::read_dir(Directory).map_err(|Why| {
		format!("cannot read `{}`: {Why}", Directory.display())
	})?;

	for Entry in Entries {
		let Entry = match Entry {
			Ok(Entry) => Entry,

			Err(_) => continue,
		};

		let Path = Entry.path();

		let Name = Entry.file_name();

		let Name = Name.to_string_lossy();

		if Path.is_dir() {
			if matches!(Name.as_ref(), "Target" | "node_modules" | ".git") {
				continue;
			}

			Walk(&Path, Out)?;

			continue;
		}

		if Path.extension().and_then(|Each| Each.to_str()) != Some("rs") {
			continue;
		}

		let Text = match fs::read_to_string(&Path) {
			Ok(Text) => Text,

			Err(_) => continue,
		};

		Out.Files += 1;

		Out.Lines += Text.lines().count();

		let Where = Path.to_string_lossy();

		if Where.ends_with("/Configuration/Build.rs")
			|| Where.contains("/Configuration/Build/")
		{
			Out.Build_Script_Lines += Text.lines().count();
		}

		let Capability = concat!("land_", "cap_");

		for Line in Text.lines() {
			let Trimmed = Line.trim();

			if Trimmed.starts_with("#[cfg(") && Trimmed.contains(Capability) {
				Out.Raw_Cfg += 1;
			}
		}

		if Text.contains("Element_Assembly!") {
			Out.Element_Assemblies += Text.matches("Element_Assembly!").count();

			for Line in Text.lines() {
				if Line.trim_start().starts_with("(\"") {
					Out.Materials += 1;
				}
			}
		}

		Out.Tests += Text.matches("#[test]").count();

		Out.Unwraps += Text.matches(".unwrap(").count();

		Out.Expects += Text.matches(".expect(").count();

		Out.Panics += Text.matches("panic!(").count();

		Out.Unreachables += Text.matches("unreachable!(").count();

		Out.Todos += Text.matches("todo!(").count();

		Out.Unimplementeds += Text.matches("unimplemented!(").count();
	}

	Ok(())
}
