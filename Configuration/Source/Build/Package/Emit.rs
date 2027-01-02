//! # Build::Package::Emit: build and write one portable package manifest
//!
//! ## Contract
//!
//! - `Build_Manifest(Source, Plan, Created_At) -> Result<Package_Manifest,
//!   String>`: validate the typed `Package_Source` labels against the canonical
//!   plan (`source` against `plan.shell`, `profile` against `plan.profile`,
//!   `variant`/`flavor` against `plan.staging`, `target` against
//!   `plan.cargoProfile`), measure `counts` from the copied `app/` tree, hash
//!   the packaged executable and node executable, compute the HTTP entrypoint
//!   presence from the copied tree, embed the full plan projection, the feature
//!   lists and the typed `buildInfo`, and stamp `Created_At`. No caller
//!   supplies counts, hashes or timestamps.
//! - `Build_Manifest_With(Source, Plan, Created_At, Known) ->
//!   Result<Package_Manifest, String>`: the same builder that reuses the known
//!   lowercase app-tree digests for the executable and node hashes instead of
//!   re-reading those files; `Build_Manifest` passes `None`.
//! - `Write_Manifest(Manifest) -> Result<Outcome, String>`: render the manifest
//!   as pretty JSON with a trailing newline, write it as UTF-8 without a BOM
//!   through `Hosted::File::WriteChangedBytes` (atomic when the bytes differ; a
//!   byte-identical existing `BUILD.json` is left untouched), hash every
//!   covered file through `Checksum::Collect_Rows`, write the canonical
//!   checksum lines through `Hosted::File::WriteChangedBytes`, and return both
//!   file digests. `Write_Manifest_With` reuses the known app-tree digests for
//!   the checksum rows through `Checksum::Collect_Rows_Known` and the rendered
//!   manifest digest for the `BUILD.json` row.
//! - `Render_Manifest(Manifest) -> Result<String, String>`: the canonical
//!   manifest text.
//! - `Build_Info_For(Land_Root, Source, Plan, Created_At)`: the typed build
//!   version projection from the product document and the package source.
//! - `MUST` refuse a package root or `app/` root that is absent, and an `app/`
//!   root outside the package root.
//! - `MUST` refuse an executable override fact without its source path.
//!
//! ## Limits
//!
//! - Does not copy files, parse build logs, discover node or run the build:
//!   `Build::Package::Source` owns derivation and `Build::Package::Copy` owns
//!   materialization. This module writes only the two manifest files at the
//!   package root.

/// The result of emitting and writing one package manifest.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
	/// The written manifest.
	pub Manifest: Package_Manifest,

	/// Uppercase SHA-256 of the written `BUILD.json` bytes.
	pub Manifest_SHA256: String,

	/// Uppercase SHA-256 of the written `SHA256SUMS.txt` bytes.
	pub Sums_SHA256: String,

	/// Number of checksum rows written.
	pub Sums_Entries: usize,
}

/// Derive the typed build info from the product document, the package source
/// and the canonical plan. Returns `None` when the product document cannot be
/// read, leaving the manifest field absent rather than guessing a version.
pub fn Build_Info_For(
	Land_Root: &Path,

	Source: &Package_Source,

	Plan: &crate::Build::Resolution::Plan::ResolutionPlanRow::Struct,

	Created_At: &str,
) -> Option<Identity::BuildInfo::Model::Struct> {
	let Document = ::CodegenProduct::Product::Read::Fn(Land_Root).ok()?;

	let Text = |Key: &str| -> Option<String> {
		Document
			.Data
			.get(Key)
			.and_then(serde_json::Value::as_str)
			.map(str::to_string)
	};

	let Commit = if Source.Commit.trim().is_empty() {
		Text("commit").unwrap_or_else(|| String::from("dev"))
	} else {
		Source.Commit.clone()
	};

	let Input = Identity::BuildInfo::Input::BuildInfoInputRow {
		Product: Text("nameShort")?,

		Version: Text("version")?,

		Channel: Text("quality").unwrap_or_else(|| String::from("development")),

		Commit,

		Build_Date: Some(Created_At.to_string()),

		Build_Kind: Some(Source.Build_Kind.clone()),

		Platform: None,

		Features: Plan.Features.clone(),
	};

	Identity::BuildInfo::Collect::Fn(&Input).ok()
}

/// Build one manifest from the typed package source, the canonical plan and the
/// copied tree.
pub fn Build_Manifest(
	Source: &Package_Source,

	Plan: &crate::Build::Resolution::Plan::ResolutionPlanRow::Struct,

	Created_At: &str,
) -> Result<Package_Manifest, String> {
	Build_Manifest_With(Source, Plan, Created_At, None)
}

/// Build one manifest from the typed package source, the canonical plan, the
/// copied tree and optional known app-tree file digests.
pub(super) fn Build_Manifest_With(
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

		Build_Info: Build_Info_For(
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

/// Write the manifest and checksum files of one built package atomically.
pub fn Write_Manifest(Manifest: &Package_Manifest) -> Result<Outcome, String> {
	Write_Manifest_With(Manifest, None)
}

/// Write the manifest and checksum files, reusing known app-tree digests and
/// leaving byte-identical package files untouched.
pub(super) fn Write_Manifest_With(
	Manifest: &Package_Manifest,

	Known: Option<&BBTreeMap<String, String>>,
) -> Result<Outcome, String> {
	let Package_Root = PathBuf::from(&Manifest.Package_Root);

	let Text = Render_Manifest(Manifest)?;

	let Manifest_SHA256 =
		crate::Build::Package::Checksum::Digest(Text.as_bytes());

	Hosted::File::WriteChangedBytes::Fn(
		&Package_Root.join(Manifest_File),
		Text.as_bytes(),
	)?;

	let _ =
		Hosted::Scan::Cache::Invalidate_Any(&Package_Root.join(Manifest_File));

	let Rows = match Known {
		Some(Known) => {
			crate::Build::Package::Checksum::Collect_Rows_Known(
				&Package_Root,
				Known,
				&Manifest_SHA256,
			)?
		},

		None => crate::Build::Package::Checksum::Collect_Rows(&Package_Root)?,
	};

	let Lines = crate::Build::Package::Checksum::Render_Lines(&Rows);

	Hosted::File::WriteChangedBytes::Fn(
		&Package_Root.join(Sums_File),
		Lines.as_bytes(),
	)?;

	let _ = Hosted::Scan::Cache::Invalidate_Any(&Package_Root.join(Sums_File));

	Ok(Outcome {
		Manifest: Manifest.clone(),

		Manifest_SHA256,

		Sums_SHA256: crate::Build::Package::Checksum::Digest(Lines.as_bytes()),

		Sums_Entries: Rows.len(),
	})
}

/// Render one manifest as canonical pretty JSON with a trailing newline.
pub fn Render_Manifest(Manifest: &Package_Manifest) -> Result<String, String> {
	let mut Text = serde_json::to_string_pretty(Manifest)
		.map_err(|Why| format!("render package manifest: {Why}"))?;

	Text.push('\n');

	Ok(Text)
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

use super::Schema::{
	Executable_Metadata,
	Manifest_File,
	Node_Metadata,
	Package_Manifest,
	Package_Source,
	Plan_Metadata,
	Schema_ID,
	Sums_File,
};
