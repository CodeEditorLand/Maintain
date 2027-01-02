//! # Template::NPMrc::Write: project the canonical `.npmrc` onto the root and every workspace Element repo
//!
//! ## Contract
//!
//! - The projection is keyed by `Hosted::Stage::Cache` with the canonical
//!   `.npmrc` source digest, the target list and the generator version. A
//!   verified hit skips rendering and every target write; a miss renders once,
//!   writes only differing targets through `Hosted::File::Writes::WriteChanged` and
//!   records every verified target file.
//! - `--DryRun` compares without writing or recording.

/// Project the canonical `.npmrc` onto the Land root and every workspace
/// Element repo; workspace-excluded Element trees are skipped.
///
/// # Errors
///
/// Returns an error when the template cannot be rendered, an existing file
/// cannot be read, or a write fails.
pub fn Fn(LandRoot: &Path, DryRun: bool) -> Result<bool, String> {
	let mut Targets: Vec<std::path::PathBuf> = vec![LandRoot.join(".npmrc")];

	for Entry in Hosted::Workspace::Element_Directories(LandRoot) {
		Targets.push(Entry.join(".npmrc"));
	}

	let Files: Vec<(String, std::path::PathBuf)> = Targets
		.into_iter()
		.map(|Target| {
			let At = crate::Stage::At(LandRoot, &Target);

			(At, Target)
		})
		.collect();

	let At_List: Vec<&str> = Files.iter().map(|(At, _)| At.as_str()).collect();

	let At_List_Text = At_List.join("\n");

	let Digest = Hosted::Digest::Parts::Fn(&[
		"land.template-npmrc/1",
		super::Source::Const,
		&At_List_Text,
	]);

	let Manager = Hosted::Stage::Cache::Manager_Of(LandRoot);

	let Identity = crate::Stage::Identity(
		"npmrc",
		&crate::Stage::Input("npmrc", &At_List_Text, &Digest),
	);

	if let Hosted::Stage::Cache::Probe::Hit(_) =
		crate::Stage::Probe(LandRoot, &Manager, &Identity)
	{
		return Ok(false);
	}

	let Text = super::Text::Fn()?;

	let mut Changed = false;

	for (_, Target) in &Files {
		let Same = match Hosted::File::Writes::Same::Text(Target, &Text) {
			Ok(Same) => Same,

			Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => false,

			Err(Cause) => {
				return Err(format!("{}: {Cause}", Target.display()));
			},
		};

		if Same {
			continue;
		}

		Changed = true;

		if DryRun {
			continue;
		}

		M!((Hosted::File::Writes::WriteChanged::Fn(Target, &Text)) |> Context(Target.display()))?;

		let _ =
			Hosted::Scan::Cache::Note_Write(LandRoot, &[Target.to_path_buf()]);
	}

	if !DryRun {
		crate::Stage::Record_Files(LandRoot, &Manager, &Identity, &Files);
	}

	Ok(Changed)
}

use std::path::Path;
