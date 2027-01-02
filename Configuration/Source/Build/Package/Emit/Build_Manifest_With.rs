//! # Build::Package::Emit::Build_Manifest_With: build one manifest reusing known app-tree digests
//!
//! ## Contract
//!
//! - `Fn(Source, Plan, Created_At, Known)`: validate labels against the canonical
//!   plan, measure counts from the copied tree, hash the packaged executable and
//!   node executable (reusing known lowercase digests when supplied), compute the
//!   HTTP entrypoint presence, embed the plan/features/build info and stamp
//!   `Created_At`.
//!
//! ## Limits
//!
//! - Builder only; `Build_Manifest::Fn` passes `None`; checksum rows stay in
//!   `Checksum`.

/// Build one manifest from the typed package source, the canonical plan, the
/// copied tree and optional known app-tree file digests.
pub(in crate::Build::Package) fn Fn(
	Source: &Package_Source,

	Plan: &crate::Build::Resolution::Plan::ResolutionPlanRow::Struct,

	Created_At: &str,

	Known: Option<&BBTreeMap<String, String>>,
) -> Result<Package_Manifest, String> {
	if Source.Build_Kind != "product" && Source.Build_Kind != "test" {
		return Err(format!(
			"package buildKind '{}' must be 'product' or 'test'",
			Source.Build_Kind
		));
	}

	let Expected_Source = match Plan.Shell.as_str() {
		"Tauri" | "Electron" => "Tauri",

		"Browser" | "Node" => "Rest",

		Other => {
			return Err(format!(
				"package plan shell '{Other}' is not a known build shell"
			));
		},
	};

	if Source.Source != Expected_Source {
		return Err(format!(
			"package source '{}' disagrees with plan shell '{}' (expected \
			 '{Expected_Source}')",
			Source.Source, Plan.Shell
		));
	}

	if Source.Profile != Plan.Profile {
		return Err(format!(
			"package profile '{}' disagrees with canonical plan profile '{}'",
			Source.Profile, Plan.Profile
		));
	}

	let Segments: Vec<&str> = Plan.Staging.split('/').collect();

	if Segments.len() != 3 {
		return Err(format!(
			"canonical plan staging '{}' is not <Preset>/<Icon>/<Profile>",
			Plan.Staging
		));
	}

	if Source.Variant != Segments[0] {
		return Err(format!(
			"package variant '{}' disagrees with plan staging '{}' (expected \
			 '{}')",
			Source.Variant, Plan.Staging, Segments[0]
		));
	}

	if Source.Flavor != Segments[1] {
		return Err(format!(
			"package flavor '{}' disagrees with plan staging '{}' (expected \
			 '{}')",
			Source.Flavor, Plan.Staging, Segments[1]
		));
	}

	let Expected_Target = match Plan.Cargo_Profile.as_str() {
		"dev" => "debug",

		_ => "release",
	};

	if Source.Target != Expected_Target {
		return Err(format!(
			"package target '{}' disagrees with plan cargoProfile '{}' \
			 (expected '{Expected_Target}')",
			Source.Target, Plan.Cargo_Profile
		));
	}

	let Package_Root = PathBuf::from(&Source.Package_Root);

	let App_Root = PathBuf::from(&Source.App_Root);

	if !Package_Root.is_dir() {
		return Err(format!(
			"package root is not a directory: {}",
			Package_Root.display()
		));
	}

	if !App_Root.is_dir() {
		return Err(format!(
			"app root is not a directory: {}",
			App_Root.display()
		));
	}

	let Package_Full = std::fs::canonicalize(&Package_Root).map_err(|Why| {
		format!("canonicalize package root {}: {Why}", Package_Root.display())
	})?;

	let App_Full = std::fs::canonicalize(&App_Root).map_err(|Why| {
		format!("canonicalize app root {}: {Why}", App_Root.display())
	})?;

	if App_Full == Package_Full || !App_Full.starts_with(&Package_Full) {
		return Err(format!(
			"app root {} is not below package root {}",
			App_Root.display(),
			Package_Root.display()
		));
	}

	let Measured = crate::Build::Package::Checksum::Count(&App_Root)?;

	let (Executable, Executable_SHA256) = match &Source.Executable {
		Some(Executable) => {
			if Executable.Name.trim().is_empty() {
				return Err(String::from("package executable name is empty"));
			}

			let SHA256 = Known_Digest(&App_Root, Known, &Executable.Name)
				.map_err(|Why| format!("hash executable: {Why}"))?;

			let (Executable_Source, Override) = match Executable.Override {
				true => {
					let Some(Executable_Source) = &Executable.Source else {
						return Err(String::from(
							"executable override facts need a source path",
						));
					};

					if Executable_Source.trim().is_empty() {
						return Err(String::from(
							"executable override facts need a source path",
						));
					}

					(Some(Executable_Source.clone()), Some(true))
				},

				false => (None, None),
			};

			(
				Some(Executable_Metadata {
					Name: Executable.Name.clone(),

					Source: Executable_Source,

					Override,

					SHA256: SHA256.clone(),
				}),
				Some(SHA256),
			)
		},

		None => (None, None),
	};

	let Node = Node_Metadata {
		Name: Source.Node.Name.clone(),

		Source: Source.Node.Source.clone(),

		Source_Version_Directory: Source.Node.Source_Version_Directory.clone(),

		Version: Source.Node.Version.clone(),

		SHA256: Known_Digest(&App_Root, Known, &Source.Node.Name)
			.map_err(|Why| format!("hash node executable: {Why}"))?,
	};

	let Plan_Record = Plan_Metadata::From_Plan(Plan);

	let Test = Source.Test.clone();

	let HTTP_Entrypoint_Present = match &Source.HTTP_Entrypoint {
		Some(Entry) if !Entry.trim().is_empty() => {
			App_Root.join(Entry).is_file()
		},

		_ => false,
	};

	Ok(Package_Manifest {
		Schema: Schema_ID.to_string(),

		Created_At: Created_At.to_string(),

		Build_Kind: Source.Build_Kind.clone(),

		Source: Source.Source.clone(),

		Variant: Source.Variant.clone(),

		Flavor: Source.Flavor.clone(),

		Profile: Source.Profile.clone(),

		Target: Source.Target.clone(),

		Plan: Some(Plan_Record),

		Features: Plan.Features.clone(),

		Build_Info: super::Build_Info_For::Fn(
			Path::new(&Source.Land_Root),
			Source,
			Plan,
			Created_At,
		),

		Air_Features: Plan.Air_Features.clone(),

		Out_Directory: Plan.Out_Directory.clone(),

		Staging: Plan.Staging.clone(),

		Shell: Plan.Shell.clone(),

		Icon: Plan.Icon.clone(),

		Commands: Plan.Commands.clone(),

		Requires_Debug_REPL: Plan.Requires_Debug_REPL,

		Bundle_Mode: Plan.Bundle_Mode.clone(),

		Commit: Source.Commit.clone(),

		Command: Source.Command.clone(),

		Host: Source.Host.clone(),

		Package_Root: Source.Package_Root.clone(),

		App_Root: Source.App_Root.clone(),

		Target_Dir: Source.Target_Dir.clone(),

		Map_Kind: Source.Map_Kind.clone(),

		Map: Source.Map.clone(),

		Destinations: Source.Destinations.clone(),

		Counts: Measured,

		Executable,

		Executable_SHA256,

		Node,

		HTTP_Entrypoint: Source.HTTP_Entrypoint.clone(),

		HTTP_Entrypoint_Present,

		Test: Test.clone(),

		Test_Build: Test,

		Notes: Source.Notes.clone(),
	})
}

/// Hash one packaged file, reusing a known lowercase app-tree digest when
/// present and returning the uppercase spelling the manifest records.
fn Known_Digest(
	App_Root: &Path,

	Known: Option<&BBTreeMap<String, String>>,

	Relative: &str,
) -> Result<String, String> {
	if let Some(Known) = Known {
		if let Some(SHA) = Known.get(Relative) {
			return Ok(SHA.to_ascii_uppercase());
		}
	}

	crate::Build::Package::Checksum::Hash_File(&App_Root.join(Relative))
}

use std::path::{Path, PathBuf};
use bbtree::unsync::BBTreeMap;
use crate::Build::Package::Schema::{Executable_Metadata, Node_Metadata, Package_Manifest, Package_Source, Plan_Metadata, Schema_ID};
