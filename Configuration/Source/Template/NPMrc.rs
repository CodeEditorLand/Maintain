//! # Template::NPMrc: the one Topcoat view for every repository's `.npmrc`
//!
//! ## Contract
//!
//! - `MUST` read the canonical `.npmrc` source from `NPMrc/Source.npmrc`
//!   through `include_str!`; this module only parses and renders (mechanism:
//!   `include_str!` + `view!`).
//! - `Template() -> impl View + use<>`: renders the parsed key/value lines
//!   through `view!` (one centralized template, no hand-copied per-repository
//!   files).
//! - `Text() -> Result<String, String>`: resolves `Template` through
//!   `Template::Render::Fn`.
//! - `Write(<LandRoot>, <DryRun>) -> Result<bool, String>`: writes the rendered
//!   `.npmrc` to `<LandRoot>/.npmrc` and every
//!   `<LandRoot>/Element/<Name>/.npmrc` when the bytes differ; returns whether
//!   any file changed.
//! - `MUST NOT` embed `.npmrc` text in this file: the source lives in the
//!   sibling `NPMrc/Source.npmrc` file (mechanism: `include_str!` only).
//! - `MUST NOT` hand-edit a repository `.npmrc`: every copy is a projection of
//!   this template (mechanism: `Write` overwrites drift on the next run).
//!
//! ## Limits
//!
//! - Does not decide the values; `NPMrc/Source.npmrc` is the current decision
//!   projection until a Store decision row owns it.
//! - Does not descend into nested directories; only direct Element repositories
//!   are projected.

use std::path::Path;

use topcoat::{
	context::Cx,
	view::{Unescaped, View, view},
};

/// The canonical `.npmrc` source, in output order.
const Source:&str = include_str!("NPMrc/Source.npmrc");

/// Parse the source into key/value lines, preserving order.
fn Lines() -> Vec<&'static str> {

	Source.lines().filter(|Each| !Each.trim().is_empty()).collect()
}

/// Render the canonical `.npmrc` as one Topcoat view.
pub fn Template() -> impl View + use<> {

	let cx = Cx::new();

	let Rendered:Vec<String> =
		Lines().into_iter().map(|Each| format!("{Each}\n")).collect();

	view! {
		for Line in Rendered {
			(Unescaped::new_unchecked(Line))
		}
	}
}

/// Resolve the canonical `.npmrc` text.
///
/// # Errors
///
/// Returns the Topcoat render error when the view cannot be resolved.
pub fn Text() -> Result<String, String> { super::Render::Fn(Template()) }

/// Project the canonical `.npmrc` onto the Land root and every Element repo.
///
/// # Errors
///
/// Returns an error when the template cannot be rendered, an existing file
/// cannot be read, or a write fails.
pub fn Write(LandRoot:&Path, DryRun:bool) -> Result<bool, String> {

	let Text = Text()?;

	let mut Targets:Vec<std::path::PathBuf> = vec![LandRoot.join(".npmrc")];

	let ElementRoot = LandRoot.join("Element");

	for Entry in Hosted::Walk::Entries(&ElementRoot) {
		let Name = Entry.file_name().and_then(|Each| Each.to_str());

		if Entry.is_dir() && !Name.unwrap_or("").starts_with('.') {
			Targets.push(Entry.join(".npmrc"));
		}
	}

	let mut Changed = false;

	for Target in Targets {
		let Existing = match std::fs::read_to_string(&Target) {
			Ok(Each) => Some(Each),

			Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => None,

			Err(Cause) => {
				return Err(format!("{}: {Cause}", Target.display()));
			},
		};

		let Differs = Existing.as_deref() != Some(Text.as_str());

		if !Differs {
			continue;
		}

		Changed = true;

		if DryRun {
			continue;
		}

		Hosted::File::Write_Changed(&Target, &Text)
			.map_err(|Each| format!("{}: {Each}", Target.display()))?;
	}

	Ok(Changed)
}
