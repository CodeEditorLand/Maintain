//! # Format::Exclusion::Project: project the exclusion mirrors write-if-changed
//!
//! ## Contract
//!
//! - `Fn(LandRoot, DryRun) -> Result<bool, String>`: validate the descriptor,
//!   probe the shared `Hosted::Stage::Cache` identity over the descriptor
//!   digest, then render and write write-if-changed: the whole
//!   `.prettierignore`, the `rustfmt.toml` `rustfmt-ignore` generated region
//!   and the `.vscode/settings.json` `settings-exclusions` generated region.
//!   Returns whether any file changed and records the three verified outputs on
//!   a real run.
//! - `MUST` refuse a missing
//!   `.prettierignore`/`rustfmt.toml`/`.vscode/settings.json` source, a missing
//!   generated-region marker and any descriptor invariant failure.
//! - `DryRun` compares without writing and reports whether anything would
//!   change.
//!
//! ## Limits
//!
//! - Does not author the non-exclusion settings in `.vscode/settings.json` or
//!   the rustfmt style options in `rustfmt.toml`; those stay hand-authored
//!   around the generated regions.

/// Project the exclusion mirrors and answer whether any file changed.
///
/// # Errors
///
/// Returns an error when the descriptor invariants fail, a generated-region
/// marker is missing, a mirror cannot be read or a write fails.
pub fn Fn(LandRoot: &Path, DryRun: bool) -> Result<bool, String> {
	super::Validate::Fn()?;

	let Input = super::Digest::Source(LandRoot);

	let Configuration = Hosted::Digest::Parts::Fn(&["maintain-format"]);

	let Identity = Hosted::Stage::Cache::Identity::New(
		"maintain-format",
		"exclusions",
		super::Digest::Version,
	)
	.With_Input(&Input)
	.With_Configuration(&Configuration);

	let Manager = Hosted::Stage::Cache::Manager_Of(LandRoot);

	if let Hosted::Stage::Cache::Probe::Hit(_) =
		Hosted::Stage::Cache::Probe(&Manager, &Identity, |Outputs| {
			Hosted::Stage::Cache::Files_Current_At(LandRoot, Outputs)
		}) {
		return Ok(false);
	}

	let mut Changed = false;

	let Prettier_Path = LandRoot.join(".prettierignore");

	Changed = Write_If_Changed(
		LandRoot,
		&DryRun,
		&Prettier_Path,
		&super::Render::Prettier(),
	)? || Changed;

	let Rustfmt_Path = LandRoot.join("rustfmt.toml");

	let Rustfmt_Text = Hosted::Scan::File::Text(&Rustfmt_Path)
		.map_err(|Cause| format!("{}: {Cause}", Rustfmt_Path.display()))?
		.to_string();

	let Rustfmt_Text = Hosted::Text::Region::Fn(
		&Rustfmt_Text,
		"rustfmt-ignore",
		&super::Render::Rustfmt(),
	)?;

	Changed =
		Write_If_Changed(LandRoot, &DryRun, &Rustfmt_Path, &Rustfmt_Text)?
			|| Changed;

	let Settings_Path = LandRoot.join(".vscode").join("settings.json");

	let Settings_Text = Hosted::Scan::File::Text(&Settings_Path)
		.map_err(|Cause| format!("{}: {Cause}", Settings_Path.display()))?
		.to_string();

	let Settings_Text = Hosted::Text::Region::Fn(
		&Settings_Text,
		"settings-exclusions",
		&super::Render::Settings(),
	)?;

	Changed =
		Write_If_Changed(LandRoot, &DryRun, &Settings_Path, &Settings_Text)?
			|| Changed;

	if DryRun {
		return Ok(Changed);
	}

	let Files: Vec<(String, PathBuf)> = vec![
		(String::from(".prettierignore"), Prettier_Path),
		(String::from("rustfmt.toml"), Rustfmt_Path),
		(String::from(".vscode/settings.json"), Settings_Path),
	];

	let mut Outputs: Vec<Hosted::Stage::Cache::Output> = Vec::new();

	for (At, Absolute) in &Files {
		if let Ok(Digest) = Hosted::Digest::File::Fn(Absolute) {
			Outputs.push(Hosted::Stage::Cache::Output {
				At: At.clone(),

				Digest,
			});
		}
	}

	if !Outputs.is_empty() {
		let Output_Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

		let Marker = Hosted::Stage::Cache::Marker::New(
			"Maintain.Format.Exclusion",
			&Identity,
			&Output_Digest,
			Outputs,
		);

		let _ = Hosted::Stage::Cache::Record(
			&Manager, LandRoot, &Identity, &Marker,
		);
	}

	Ok(Changed)
}

fn Write_If_Changed(
	LandRoot: &Path,

	DryRun: &bool,

	Path: &Path,

	Text: &str,
) -> Result<bool, String> {
	let Same = match Hosted::File::Writes::Same::Text(Path, Text) {
		Ok(Same) => Same,

		Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => false,

		Err(Cause) => {
			return Err(format!("{}: {Cause}", Path.display()));
		},
	};

	if Same {
		return Ok(false);
	}

	if *DryRun {
		return Ok(true);
	}

	Hosted::File::Writes::WriteChanged::Fn(Path, Text)
		.map_err(|Cause| format!("{}: {Cause}", Path.display()))?;

	let _ = Hosted::Scan::Cache::Note_Write(LandRoot, &[Path.to_path_buf()]);

	Ok(true)
}

use std::path::{Path, PathBuf};
