//! # Derive::Run: one projection, end to end
//!
//! ## What this is
//!
//! The verb body: resolve the source and plan paths against the Land
//! root, read the text, project the named class, print the counts and
//! notes, and write the plan file unless the run is a dry run.
//!
//! ## Why it exists
//!
//! The producer must be runnable on its own, twice, with identical
//! results, and against a mutated fixture as easily as against upstream.
//! Keeping the whole interface to one path pair is what makes the mutation
//! experiment one command rather than one code change.
//!
//! ## What it refuses
//!
//! - A guessed root: the caller resolves the Land root and passes it.
//! - A partial write: the plan file is written only after the projection
//!   succeeded, and never during a dry run.
//! - An absolute path in the projection: the recorded path is relative to the
//!   Land root whenever the source is inside it, so a projection is portable
//!   between checkouts.

use std::path::{Path, PathBuf};

use serde::Serialize;

use super::Editor::{
	Extract,
	Project::{SourceIdentity, Type},
};

/// Project one module and write its plan file.
pub fn Fn(
	LandRoot:&Path,

	Source:&str,

	Out:&str,

	Revision:Option<&str>,

	Type:&str,

	Dependency:&[String],

	DryRun:bool,
) -> crate::Runtime::Error::Result::Type<()> {
	let SourcePath = Resolve(LandRoot, Source);

	let OutPath = Resolve(LandRoot, Out);

	let Text = std::fs::read_to_string(&SourcePath).map_err(|Error| {
		crate::Runtime::Error::Enum::Refused(format!(
			"Derive: cannot read `{}`: {Error}",
			SourcePath.display()
		))
	})?;

	let Identity = Record(LandRoot, &SourcePath);

	// A selected type names types from the modules it imports. Those imports
	// are the projection's dependencies, so the graph is read from the source
	// rather than restated on the command line.
	let Auto = Imported(LandRoot, &SourcePath, &Text)?;

	// A selected type may name a type from another module - `Range` names
	// `Position` - and a consumer cannot emit a struct whose field type it has
	// never seen. Dependencies are projected first, because the primary's own
	// extraction needs their field lists to type a construction across the
	// module boundary.
	let mut Known:Vec<Type> = Vec::new();

	let mut Provenance:Vec<SourceIdentity> = Vec::new();

	let mut Note:Vec<String> = Vec::new();

	let mut Symbol = 0usize;

	let mut Supported = 0usize;

	let mut Unsupported = 0usize;

	let mut Combined:Vec<String> = Dependency.to_vec();

	for Each in Auto {
		if !Combined.contains(&Each) {
			Combined.push(Each);
		}
	}

	for Each in &Combined {
		let (Written, Type) = Split(Each)?;

		let Path = Resolve(LandRoot, &Written);

		let Text = std::fs::read_to_string(&Path).map_err(|Error| {
			crate::Runtime::Error::Enum::Refused(format!(
				"Derive: cannot read `{}`: {Error}",
				Path.display()
			))
		})?;

		let Identity = Record(LandRoot, &Path);

		let Dep = Extract::Fn(&Extract::Request {
			Text:&Text,

			Path:&Identity,

			Revision:Revision.unwrap_or("unknown"),

			Type:&Type,

			// A dependency is extracted with everything already carried, so a
			// type it names from a module the primary also imports resolves.
			// Without this, `Range` keeps its own `IPosition` parameters and
			// the merged plan refuses them.
			Known:&Known,
		})
		.map_err(|Errors| {
			crate::Runtime::Error::Enum::Refused(format!(
				"Derive: {Identity} did not parse:\n{}",
				Errors.join("\n")
			))
		})?;

		Known.extend(Dep.Module.Type);

		Provenance.push(Dep.Source);

		Symbol += Dep.Diagnostic.Symbol;

		Supported += Dep.Diagnostic.Supported;

		Unsupported += Dep.Diagnostic.Unsupported;

		for Each in Dep.Diagnostic.Note {
			Note.push(format!("{Type}: {Each}"));
		}
	}

	let mut Projection = Extract::Fn(&Extract::Request {
		Text:&Text,

		Path:&Identity,

		Revision:Revision.unwrap_or("unknown"),

		Type,

		Known:&Known,
	})
	.map_err(|Errors| {
		crate::Runtime::Error::Enum::Refused(format!(
			"Derive: {Identity} did not parse:\n{}",
			Errors.join("\n")
		))
	})?;

	Projection.Source.Dependency = Provenance;

	Projection.Module.Type.extend(Known);

	Projection.Diagnostic.Symbol += Symbol;

	Projection.Diagnostic.Supported += Supported;

	Projection.Diagnostic.Unsupported += Unsupported;

	Projection.Diagnostic.Note.extend(Note);

	println!(
		"{Type} · {Identity} · {} symbol · {} realised · {} refused · {} bytes",
		Projection.Diagnostic.Symbol,
		Projection.Diagnostic.Supported,
		Projection.Diagnostic.Unsupported,
		Projection.Source.Bytes,
	);

	for Each in &Projection.Diagnostic.Note {
		println!("  · {Each}");
	}

	// Tab-indented, matching the JSON this tree already writes: Mountain's
	// `build.rs` uses the same formatter for `tauri.conf.json`, so a plan file
	// and a build file read alike.
	let mut Serializer = serde_json::Serializer::with_formatter(
		Vec::new(),
		serde_json::ser::PrettyFormatter::with_indent(b"\t"),
	);

	Projection.serialize(&mut Serializer).map_err(|Error| {
		crate::Runtime::Error::Enum::Refused(format!(
			"Derive: cannot serialise the projection: {Error}"
		))
	})?;

	let mut Text =
		String::from_utf8(Serializer.into_inner()).map_err(|Error| {
			crate::Runtime::Error::Enum::Refused(format!(
				"Derive: cannot encode the projection: {Error}"
			))
		})?;

	// `.editorconfig` requires a final newline and serde writes none, so the
	// plan file states the requirement instead of inheriting whatever the
	// last writer happened to leave.
	Text.push('\n');

	match DryRun {
		true => {
			println!("{Text}");

			Ok(())
		},

		false => {
			if let Some(Parent) = OutPath.parent() {
				std::fs::create_dir_all(Parent).map_err(|Error| {
					crate::Runtime::Error::Enum::Refused(format!(
						"Derive: cannot create `{}`: {Error}",
						Parent.display()
					))
				})?;
			}

			std::fs::write(&OutPath, Text).map_err(|Error| {
				crate::Runtime::Error::Enum::Refused(format!(
					"Derive: cannot write `{}`: {Error}",
					OutPath.display()
				))
			})?;

			println!("wrote {}", OutPath.display());

			Ok(())
		},
	}
}

/// The path a caller wrote, resolved against the Land root.
fn Resolve(LandRoot:&Path, Written:&str) -> PathBuf {
	let Candidate = Path::new(Written);

	match Candidate.is_absolute() {
		true => Candidate.to_path_buf(),

		false => LandRoot.join(Candidate),
	}
}

/// The class imports of one module, resolved against its own directory.
///
/// A relative specifier is the only one this resolves: a package import names
/// something outside the pinned tree, and inventing a resolution for it would
/// be a guess. A name that resolves to an interface, a constant or a function
/// is skipped - only a class can be projected.
fn Imported(
	LandRoot:&Path,

	Source:&Path,

	Text:&str,
) -> crate::Runtime::Error::Result::Type<Vec<String>> {
	let Identity = Record(LandRoot, Source);

	let Dir = Source.parent().unwrap_or(LandRoot);

	let mut Out:Vec<String> = Vec::new();

	for Each in Extract::Import(Text, &Identity).map_err(|Errors| {
		crate::Runtime::Error::Enum::Refused(format!(
			"Derive: {Identity} did not parse:\n{}",
			Errors.join("\n")
		))
	})? {
		match Each.From.starts_with('.') {
			true => {},

			false => continue,
		}

		let Base = Dir.join(&Each.From);

		let Candidate = [Base.with_extension("ts"), Base.join("index.ts")]
			.into_iter()
			.find(|Each| Each.exists());

		let File = match Candidate {
			Some(File) => File,

			None => continue,
		};

		let Declared = std::fs::read_to_string(&File).map_err(|Error| {
			crate::Runtime::Error::Enum::Refused(format!(
				"Derive: cannot read `{}`: {Error}",
				File.display()
			))
		})?;

		let Relative = Record(LandRoot, &File);

		let Found =
			Extract::Has(&Declared, &Relative, &Each.Name).map_err(|Errors| {
				crate::Runtime::Error::Enum::Refused(format!(
					"Derive: {Relative} did not parse:\n{}",
					Errors.join("\n")
				))
			})?;

		match Found {
			true => Out.push(format!("{Relative}:{}", Each.Name)),

			false => {},
		}
	}

	Ok(Out)
}

/// Split one `path:Type` dependency argument.
fn Split(
	Written:&str,
) -> crate::Runtime::Error::Result::Type<(String, String)> {
	match Written.rsplit_once(':') {
		Some((Path, Type)) if !Path.is_empty() && !Type.is_empty() => {
			Ok((Path.to_string(), Type.to_string()))
		},

		_ => {
			Err(crate::Runtime::Error::Enum::Refused(format!(
				"Derive: `--Dependency {Written}` is not `path:Type`"
			)))
		},
	}
}

/// The repository-relative path a projection records.
fn Record(LandRoot:&Path, Source:&Path) -> String {
	match Source.strip_prefix(LandRoot) {
		Ok(Relative) => Relative.display().to_string(),

		Err(_) => Source.display().to_string(),
	}
}
