//! # Template::CargoConfig::Project::Write: project the shared Cargo config onto the workspace root
//!
//! ## Contract
//!
//! - One target: `<LandRoot>/.cargo/config.toml`. The target is keyed by
//!   `Hosted::Stage::Cache` with the target selector and the existing file
//!   digest. A verified hit skips parsing, rendering and writing; a miss
//!   renders the shared head and tail, writes write-if-changed when not
//!   `DryRun` and records the verified file digest.
//! - `MUST NOT` write an Element `.cargo/config.toml`: the root owns every
//!   `[profile.dev.package.*]` table so the shared target directory holds one
//!   artifact per crate for every working directory.

/// Project the shared Cargo config onto the workspace root
/// `.cargo/config.toml`.
///
/// # Errors
///
/// Returns an error when a source cannot be parsed, an existing file cannot be
/// read, or a write fails.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Result<bool, String> {
	let Target = LandRoot.join(".cargo/config.toml");

	let At = crate::Template::Stage::At(LandRoot, &Target);

	let Manager = Hosted::Stage::Cache::Manager_Of(LandRoot);

	let Existing = match std::fs::read_to_string(&Target) {
		Ok(Each) => Some(Each),

		Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => None,

		Err(Cause) => {
			return Err(format!("{}: {Cause}", Target.display()));
		},
	};

	let Input_Digest =
		Hosted::Stage::Digest_Parts(&["land.template-cargo-config/1", &At]);

	let Slot = format!("cargo-config/{At}");

	let Identity = crate::Template::Stage::Identity(
		&Slot,
		&crate::Template::Stage::Input("cargo-config", &At, &Input_Digest),
	);

	if let Hosted::Stage::Cache::Probe::Hit(_) =
		crate::Template::Stage::Probe(LandRoot, &Manager, &Identity)
	{
		return Ok(false);
	}

	let Text = super::super::View::Text::Fn()?;

	if Existing.as_deref() == Some(Text.as_str()) {
		if !DryRun {
			crate::Template::Stage::Record_File(
				LandRoot, &Manager, &Identity, &At, &Target,
			);
		}

		return Ok(false);
	}

	if DryRun {
		return Ok(true);
	}

	M!((Hosted::File::WriteChanged::Fn(&Target, &Text)) |> Context(Target.display()))?;

	let _ = Hosted::Scan::Cache::Note_Write(LandRoot, &[Target.clone()]);

	crate::Template::Stage::Record_File(
		LandRoot, &Manager, &Identity, &At, &Target,
	);

	Ok(true)
}

use std::path::Path;
