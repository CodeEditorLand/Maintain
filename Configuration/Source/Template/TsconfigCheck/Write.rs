//! # Template::TsconfigCheck::Write: project the config onto every existing workspace Element `tsconfig.check.json` with a model
//!
//! ## Contract
//!
//! - Each target is keyed by `Hosted::Stage::Cache` with the Element name and
//!   target selector. A verified hit skips reading, rendering and writing; a
//!   miss renders, compares, writes write-if-changed when not `DryRun` and
//!   records the verified file digest.

/// Project the config onto every existing workspace Element
/// `tsconfig.check.json` with a model; workspace-excluded Element trees are
/// skipped.
///
/// # Errors
///
/// Returns an error when rendering, reading or writing fails.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Result<bool, String> {
	let Models = super::Models::Fn();

	let Manager = Hosted::Stage::Cache::Manager_Of(LandRoot);

	let mut Changed = false;

	for Entry in Hosted::Workspace::Element_Directories(LandRoot) {
		let Some(Name) = Entry.file_name().and_then(|Each| Each.to_str())
		else {
			continue;
		};

		let Target = Entry.join("tsconfig.check.json");

		if !Target.is_file() {
			continue;
		}

		let Some((_, Model)) = Models.iter().find(|(Key, _)| *Key == Name)
		else {
			continue;
		};

		let At = crate::Template::Stage::At(LandRoot, &Target);

		let Input_Digest = Hosted::Stage::Digest_Parts(&[
			"land.template-tsconfig/1",
			Name,
			&At,
		]);

		let Slot = format!("tsconfig/{Name}");

		let Identity = crate::Template::Stage::Identity(
			&Slot,
			&crate::Template::Stage::Input("tsconfig", &At, &Input_Digest),
		);

		if let Hosted::Stage::Cache::Probe::Hit(_) =
			crate::Template::Stage::Probe(LandRoot, &Manager, &Identity)
		{
			continue;
		}

		let Existing = M!((std::fs::read_to_string(&Target)) |> Context(Target.display()))?;

		let Text = super::Text::Fn(Name, Model)?;

		if Existing == Text {
			if !DryRun {
				crate::Template::Stage::Record_File(
					LandRoot, &Manager, &Identity, &At, &Target,
				);
			}

			continue;
		}

		Changed = true;

		if DryRun {
			continue;
		}

		M!((Hosted::File::WriteChanged::Fn(&Target, &Text)) |> Context(Target.display()))?;

		let _ = Hosted::Scan::Cache::Note_Write(LandRoot, &[Target.clone()]);

		crate::Template::Stage::Record_File(
			LandRoot, &Manager, &Identity, &At, &Target,
		);
	}

	Ok(Changed)
}

use std::path::Path;
