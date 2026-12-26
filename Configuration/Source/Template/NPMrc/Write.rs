//! # Template::NPMrc::Write: project the canonical `.npmrc` onto the root and every Element repo

/// Project the canonical `.npmrc` onto the Land root and every Element repo.
///
/// # Errors
///
/// Returns an error when the template cannot be rendered, an existing file
/// cannot be read, or a write fails.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Result<bool, String> {

	let Text = super::Text::Fn()?;

	let mut Targets:Vec<std::path::PathBuf> = vec![LandRoot.join(".npmrc")];

	let ElementRoot = LandRoot.join("Element");

	for Entry in Hosted::Walk::Entries::Fn(&ElementRoot) {
		let Name = Entry.file_name().and_then(|Each| Each.to_str());

		if Entry.is_dir() && !Name.unwrap_or("").starts_with('.') {
			Targets.push(Entry.join(".npmrc"));
		}
	}

	let mut Changed = false;

	for Target in Targets {
		if !((match std::fs::read_to_string(&Target) {
			Ok(Each) => Some(Each),

			Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => None,

			Err(Cause) => {
				return Err(format!("{}: {Cause}", Target.display()));
			},
		})
		.as_deref()
			!= Some(Text.as_str()))

		{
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
