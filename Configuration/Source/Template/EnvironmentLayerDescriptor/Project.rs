//! # Template::EnvironmentLayerDescriptor::Project: project every env layer, sample and land-config block
//!
//! ## Contract
//!
//! - `Fn(LandRoot, DryRun) -> Result<bool, String>`: validate the descriptor,
//!   then project every `Layer` dev file and every declared `.Sample` fallback
//!   as digest-keyed, write-if-changed outputs through
//!   `TemplateCore::Stage::Project_Text`; remove any stale `.env.Land*` file at
//!   the root that the descriptor no longer declares; then replace the
//!   `environment-inventory`, `environment-prefixes` and `profile-aliases`
//!   generated regions of `.vscode/land-config.json` and the
//!   `environment-ignores` generated region of `.gitignore` through
//!   `Hosted::Text::Region` and write each write-if-changed; validate that
//!   `turbo.json` covers every projected env file and vocabulary name
//!   (`Validate::Turbo`). Returns whether any file changed.
//! - `MUST` derive every output byte from `Source` through `Render` (mechanism:
//!   one `Source_Digest` identity per slot plus the per-slot selector; no hand
//!   JSON inventory and no second `.env.Land*` table lives here).
//! - `MUST` keep `.Sample` fallback semantics: every `Sample::Same` layer
//!   projects its byte-identical `.Sample` file, every `Sample::Own` layer
//!   projects its own chunk list and every `Sample::Absent` layer projects no
//!   `.Sample` file.
//! - Refuses a missing land-config.json, a land-config.json without the
//!   generated-region markers, a descriptor invariant failure and any write or
//!   stale-file removal failure.
//! - `DryRun` compares without writing or deleting and still reports whether
//!   anything would change.
//!
//! ## Limits
//!
//! - Does not author or validate the hand-authored land-config sections outside
//!   the three generated regions; `Configuration::Load` still parses the whole
//!   JSON5 file.
//! - Does not resolve or apply environment values at build time; consumers read
//!   the projected files through their existing owners.

/// Project every layered env file, `.Sample` fallback and land-config generated
/// region.
///
/// # Errors
///
/// Returns an error when the descriptor invariants fail, a generated-region
/// marker is missing, land-config.json cannot be read or a file cannot be
/// written or removed.
pub fn Fn(LandRoot: &Path, DryRun: bool) -> Result<bool, String> {
	super::Validate::Fn()?;

	super::Validate::Turbo(LandRoot)?;

	let Manager = Hosted::Stage::Cache::Manager_Of(LandRoot);

	let Source_Digest = super::Digest::Source(LandRoot);

	let mut Changed = false;

	for Layer in super::Source::Layers::Table::Fn() {
		let Slot = format!("environment/{}", Layer.File);

		let Each = ::TemplateCore::Stage::Project_Text(
			LandRoot,
			&Manager,
			&Slot,
			Layer.File,
			&Source_Digest,
			DryRun,
			|| Ok(super::Render::Layer(Layer)),
		)?;

		Changed = Changed || Each;

		if let Some(Text) = super::Render::Sample(Layer) {
			let Sample_File = format!("{}.Sample", Layer.File);

			let Each = ::TemplateCore::Stage::Project_Text(
				LandRoot,
				&Manager,
				&format!("environment/{Sample_File}"),
				&Sample_File,
				&Source_Digest,
				DryRun,
				|| Ok(Text),
			)?;

			Changed = Changed || Each;
		}
	}

	let mut Expected: BBTreeSet<String> = BBTreeSet::new();

	for Layer in super::Source::Layers::Table::Fn() {
		Expected.insert(Layer.File.to_string());

		if !matches!(Layer.Sample, super::Model::Sample::Absent) {
			Expected.insert(format!("{}.Sample", Layer.File));
		}
	}

	let mut Stale: Vec<PathBuf> = Vec::new();

	for Entry in Hosted::Walk::Entries::Fn(LandRoot) {
		let Some(Name) = Entry.file_name().and_then(|Each| Each.to_str())
		else {
			continue;
		};

		let Name = Name.to_string();

		if Name.starts_with(".env.Land") && !Expected.contains(&Name) {
			Stale.push(Entry);
		}
	}

	if !Stale.is_empty() {
		Changed = true;

		if !DryRun {
			for Path in Stale {
				std::fs::remove_file(&Path)
					.map_err(|Cause| format!("{}: {Cause}", Path.display()))?;
			}
		}
	}

	let Config_Path = LandRoot.join(crate::Configuration::Load::Config_File);

	let Each = ::TemplateCore::Stage::Project_Text(
		LandRoot,
		&Manager,
		"environment/land-config",
		crate::Configuration::Load::Config_File,
		&Source_Digest,
		DryRun,
		|| {
			let Source = Hosted::Scan::File::Text(&Config_Path)
				.map_err(|Cause| format!("{}: {Cause}", Config_Path.display()))?
				.to_string();

			let Source = Hosted::Text::Region::Fn(
				&Source,
				"environment-inventory",
				&super::Render::Inventory(),
			)?;

			let Source = Hosted::Text::Region::Fn(
				&Source,
				"environment-prefixes",
				&super::Render::Environment_Prefixes(),
			)?;

			let Source = Hosted::Text::Region::Fn(
				&Source,
				"profile-aliases",
				&super::Render::Profile_Aliases(),
			)?;

			Ok(Source)
		},
	)?;

	Changed = Changed || Each;

	let Gitignore_Path = LandRoot.join(".gitignore");

	let Each = ::TemplateCore::Stage::Project_Text(
		LandRoot,
		&Manager,
		"environment/gitignore",
		".gitignore",
		&Source_Digest,
		DryRun,
		|| {
			let Source = Hosted::Scan::File::Text(&Gitignore_Path)
				.map_err(|Cause| {
					format!("{}: {Cause}", Gitignore_Path.display())
				})?
				.to_string();

			Hosted::Text::Region::Fn(
				&Source,
				"environment-ignores",
				&super::Render::Gitignore(),
			)
		},
	)?;

	Changed = Changed || Each;

	Ok(Changed)
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
