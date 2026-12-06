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

use super::Editor::Extract;

/// Project one module and write its plan file.
pub fn Fn(
	LandRoot:&Path,

	Source:&str,

	Out:&str,

	Revision:Option<&str>,

	Type:&str,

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

	let Projection = Extract::Fn(&Extract::Request {
		Text:&Text,

		Path:&Identity,

		Revision:Revision.unwrap_or("unknown"),

		Type,
	})
	.map_err(|Errors| {
		crate::Runtime::Error::Enum::Refused(format!(
			"Derive: {Identity} did not parse:\n{}",
			Errors.join("\n")
		))
	})?;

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

/// The repository-relative path a projection records.
fn Record(LandRoot:&Path, Source:&Path) -> String {
	match Source.strip_prefix(LandRoot) {
		Ok(Relative) => Relative.display().to_string(),

		Err(_) => Source.display().to_string(),
	}
}
