//! # Template::TsconfigCheck::Write: project the config onto every existing Element `tsconfig.check.json` with a model

/// Project the config onto every existing Element `tsconfig.check.json` with a
/// model.
///
/// # Errors
///
/// Returns an error when rendering, reading or writing fails.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Result<bool, String> {

	let Models = super::Models::Fn();

	let mut Changed = false;

	for Entry in Hosted::Walk::Entries::Fn(&LandRoot.join("Element")) {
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

		let Existing = std::fs::read_to_string(&Target)
			.map_err(|Cause| format!("{}: {Cause}", Target.display()))?;

		let Text = super::Text::Fn(Name, Model)?;

		if Existing == Text {
			continue;
		}

		Changed = true;

		if DryRun {
			continue;
		}

		Hosted::File::WriteChanged::Fn(&Target, &Text)
			.map_err(|Each| format!("{}: {Each}", Target.display()))?;
	}

	Ok(Changed)
}

use std::path::Path;
