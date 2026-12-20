//! # Template::Npmrc: the one Topcoat view for every repository's `.npmrc`
//!
//! ## Contract
//!
//! - `Template() -> impl View + use<>`: renders the canonical `.npmrc`
//!   key/value lines through `view!` (one centralized template, no hand-copied
//!   per-repository files).
//! - `Text() -> Result<String, String>`: resolves `Template` through
//!   `Template::Render::Fn`.
//! - `Write(<LandRoot>, <DryRun>) -> Result<bool, String>`: writes the rendered
//!   `.npmrc` to `<LandRoot>/.npmrc` and every
//!   `<LandRoot>/Element/<Name>/.npmrc` when the bytes differ; returns whether
//!   any file changed.
//! - `MUST NOT` hand-edit a repository `.npmrc`: every copy is a projection of
//!   this template (mechanism: `Write` overwrites drift on the next run).
//!
//! ## Limits
//!
//! - Does not decide the values; the `Lines` table below is the current
//!   decision projection until a Store decision row owns it.
//! - Does not descend into nested directories; only direct Element repositories
//!   are projected.

use std::path::Path;

use topcoat::{
	context::Cx,
	view::{Unescaped, View, view},
};

/// The canonical `.npmrc` lines, in output order.
pub const Lines:&[&str] = &[
	"auto-install-peers=true",
	"hoist=true",
	"init-author-email=\"Source/Open@Editor.Land\"",
	"init-author-name=\"Source/Open\"",
	"init-author-url=\"https://Editor.Land\"",
	"init-description=\"\"",
	"init-license=\"SEE LICENSE IN LICENSE\"",
	"init-version=0.0.1",
	"legacy-peer-deps=true",
	"link-workspace-packages=deep",
	"minimum-release-age=0",
	"node_options=--max-old-space-size=32768",
	"node-linker=isolated",
	"node-options=--max-old-space-size=32768",
	"prefer-frozen-lockfile=false",
	"prefer-workspace-packages=true",
	"registry=https://registry.npmjs.org/",
	"shamefully-hoist=true",
	"shared-workspace-lockfile=true",
	"strict-peer-dependencies=false",
	"unsafe-perm=true",
	"use-beta-cli=true",
];

/// Render the canonical `.npmrc` as one Topcoat view.
pub fn Template() -> impl View + use<> {
	let cx = Cx::new();

	let Rendered:Vec<String> =
		Lines.iter().map(|Each| format!("{Each}\n")).collect();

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
