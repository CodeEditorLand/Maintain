//! # Template::CargoConfig::Project::Write: project the shared Cargo config onto the root and existing workspace Element configs

/// Project the shared Cargo config onto the root and existing workspace
/// Element configs; workspace-excluded Element trees are skipped.
///
/// # Errors
///
/// Returns an error when a source cannot be parsed, an existing file cannot be
/// read, or a write fails.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Result<bool, String> {
	let mut Targets:Vec<(std::path::PathBuf, bool)> =
		vec![(LandRoot.join(".cargo/config.toml"), true)];

	for Entry in crate::Build::Resolution::WorkspaceTopology::Member::Element_Directories(
		LandRoot,
	) {
		let Config = Entry.join(".cargo/config.toml");

		if Config.is_file() {
			Targets.push((Config, false));
		}
	}

	let mut Changed = false;

	for (Target, IsRoot) in Targets {
		let Existing = match std::fs::read_to_string(&Target) {
			Ok(Each) => Some(Each),

			Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => None,

			Err(Cause) => {
				return Err(format!("{}: {Cause}", Target.display()));
			},
		};

		let Hot = match Existing.as_deref() {
			Some(Text) => super::HotOf::Fn(Text)?,

			None => None,
		};

		let Hot = Hot.as_deref().unwrap_or("");

		let Text = if IsRoot {
			super::super::View::Text::Fn(Hot)?
		} else {
			super::super::View::Element::Fn(Hot)?
		};

		if Existing.as_deref() == Some(Text.as_str()) {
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
