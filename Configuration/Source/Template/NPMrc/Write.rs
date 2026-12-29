//! # Template::NPMrc::Write: project the canonical `.npmrc` onto the root and every workspace Element repo

/// Project the canonical `.npmrc` onto the Land root and every workspace
/// Element repo; workspace-excluded Element trees are skipped.
///
/// # Errors
///
/// Returns an error when the template cannot be rendered, an existing file
/// cannot be read, or a write fails.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Result<bool, String> {
	let Text = super::Text::Fn()?;

	let mut Targets:Vec<std::path::PathBuf> = vec![LandRoot.join(".npmrc")];

	for Entry in crate::Build::Resolution::WorkspaceTopology::Member::Element_Directories(
		LandRoot,
	) {
		Targets.push(Entry.join(".npmrc"));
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

		M!((Hosted::File::WriteChanged::Fn(&Target, &Text)) |> Context(Target.display()))?;
	}

	Ok(Changed)
}

use std::path::Path;
