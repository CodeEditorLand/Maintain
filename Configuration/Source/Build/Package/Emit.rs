//! # Build::Package::Emit: build and write one portable package manifest
//!
//! ## Contract
//!
//! - `Emit_Package(Input, Land_Root) -> Result<Outcome, String>`: read the
//!   `Package_Facts` JSON the copy driver wrote, resolve the canonical plan
//!   with `Build::Resolution::Plan::Fn`, build the `Package_Manifest`, write
//!   `BUILD.json` and `SHA256SUMS.txt` into the package root and return the
//!   manifest plus its digests. Nothing is written when facts, plan labels or
//!   the copied tree are refused.
//! - `Build_Manifest(Facts, Plan, Created_At) -> Result<Package_Manifest,
//!   String>`: validate the manual labels against the canonical plan (`source`
//!   against `plan.shell`, `variant`/`flavor` against `plan.staging`, `target`
//!   against `plan.cargoProfile`), measure `counts` from the copied `app/`
//!   tree, hash the packaged executable and node executable, embed the full
//!   plan projection and the feature lists, and stamp `Created_At`. The copy
//!   driver never supplies counts, hashes or timestamps.
//! - `Write_Manifest(Manifest) -> Result<Outcome, String>`: render the manifest
//!   as pretty JSON with a trailing newline, write it as UTF-8 without a BOM,
//!   hash every covered file through `Checksum::Collect_Rows`, write the
//!   canonical checksum lines as UTF-8 without a BOM, and return both file
//!   digests.
//! - `Render_Manifest(Manifest) -> Result<String, String>`: the canonical
//!   manifest text.
//! - `MUST` refuse a package root or `app/` root that is absent, and an `app/`
//!   root outside the package root.
//! - `MUST` refuse an executable override fact without its source path.
//!
//! ## Limits
//!
//! - Does not copy files, parse build logs, discover node or run the build: the
//!   caller owns those facts. It never rewrites an existing package's `app/`
//!   tree; it only writes the two manifest files at the package root.

/// The result of emitting and writing one package manifest.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {

	/// The written manifest.
	pub Manifest:Package_Manifest,

	/// Uppercase SHA-256 of the written `BUILD.json` bytes.
	pub Manifest_SHA256:String,

	/// Uppercase SHA-256 of the written `SHA256SUMS.txt` bytes.
	pub Sums_SHA256:String,

	/// Number of checksum rows written.
	pub Sums_Entries:usize,
}

/// Read the facts file, resolve the plan, build and write the package manifest.
pub fn Emit_Package(Input:&Path, Land_Root:&Path) -> Result<Outcome, String> {

	let Text = std::fs::read_to_string(Input).map_err(|Why| {
		format!("read package facts {}: {Why}", Input.display())
	})?;

	let Facts:Package_Facts = serde_json::from_str(&Text).map_err(|Why| {
		format!("parse package facts {}: {Why}", Input.display())
	})?;

	let Plan =
		crate::Build::Resolution::Plan::Fn(Land_Root, &Facts.Profile, &[])
			.map_err(|Why| {
				format!("resolve build plan for '{}': {Why}", Facts.Profile)
			})?;

	let Created_At = chrono::Local::now()
		.to_rfc3339_opts(chrono::SecondsFormat::AutoSi, false);

	let mut Manifest = Build_Manifest(&Facts, &Plan, &Created_At)?;

	Manifest.Build_Info = Build_Info_For(Land_Root, &Facts, &Plan, &Created_At);

	Write_Manifest(&Manifest)
}

/// Derive the typed build info from the product document, the package facts
/// and the canonical plan. Returns `None` when the product document cannot be
/// read, leaving the manifest field absent rather than guessing a version.
fn Build_Info_For(
	Land_Root:&Path,

	Facts:&Package_Facts,

	Plan:&crate::Build::Resolution::Plan::Struct,

	Created_At:&str,
) -> Option<Identity::BuildInfo::Struct> {

	let Document = crate::Codegen::Product::Read::Fn(Land_Root).ok()?;

	let Text = |Key:&str| -> Option<String> {
		Document
			.Data
			.get(Key)
			.and_then(serde_json::Value::as_str)
			.map(str::to_string)
	};

	let Commit = if Facts.Commit.trim().is_empty() {
		Text("commit").unwrap_or_else(|| String::from("dev"))
	} else {
		Facts.Commit.clone()
	};

	let Input = Identity::BuildInfo::Input::Struct {
		Product:Text("nameShort")?,

		Version:Text("version")?,

		Channel:Text("quality").unwrap_or_else(|| String::from("development")),

		Commit,

		Build_Date:Some(Created_At.to_string()),

		Build_Kind:Some(Facts.Build_Kind.clone()),

		Platform:None,

		Features:Plan.Features.clone(),
	};

	Identity::BuildInfo::Collect::Fn(&Input).ok()
}

/// Build one manifest from facts, the canonical plan and the copied tree.
pub fn Build_Manifest(
	Facts:&Package_Facts,

	Plan:&crate::Build::Resolution::Plan::Struct,

	Created_At:&str,
) -> Result<Package_Manifest, String> {

	if Facts.Build_Kind != "product" && Facts.Build_Kind != "test" {
		return Err(format!(
			"package buildKind '{}' must be 'product' or 'test'",

			Facts.Build_Kind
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

	if Facts.Source != Expected_Source {
		return Err(format!(
			"package source '{}' disagrees with plan shell '{}' (expected \
			 '{Expected_Source}')",
			Facts.Source, Plan.Shell
		));
	}

	if Facts.Profile != Plan.Profile {
		return Err(format!(
			"package profile '{}' disagrees with canonical plan profile '{}'",

			Facts.Profile, Plan.Profile
		));
	}

	let Segments:Vec<&str> = Plan.Staging.split('/').collect();

	if Segments.len() != 3 {
		return Err(format!(
			"canonical plan staging '{}' is not <Preset>/<Icon>/<Profile>",

			Plan.Staging
		));
	}

	if Facts.Variant != Segments[0] {
		return Err(format!(
			"package variant '{}' disagrees with plan staging '{}' (expected \
			 '{}')",
			Facts.Variant, Plan.Staging, Segments[0]
		));
	}

	if Facts.Flavor != Segments[1] {
		return Err(format!(
			"package flavor '{}' disagrees with plan staging '{}' (expected \
			 '{}')",
			Facts.Flavor, Plan.Staging, Segments[1]
		));
	}

	let Expected_Target = match Plan.Cargo_Profile.as_str() {
		"dev" => "debug",

		_ => "release",
	};

	if Facts.Target != Expected_Target {
		return Err(format!(
			"package target '{}' disagrees with plan cargoProfile '{}' \
			 (expected '{Expected_Target}')",
			Facts.Target, Plan.Cargo_Profile
		));
	}

	let Package_Root = PathBuf::from(&Facts.Package_Root);

	let App_Root = PathBuf::from(&Facts.App_Root);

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

	let (Executable, Executable_SHA256) = match &Facts.Executable {
		Some(Executable) => {
			if Executable.Name.trim().is_empty() {
				return Err(String::from("package executable name is empty"));
			}

			let Executable_Path = App_Root.join(&Executable.Name);

			let SHA256 =
				crate::Build::Package::Checksum::Hash_File(&Executable_Path)
					.map_err(|Why| format!("hash executable: {Why}"))?;

			let (Source, Override) = match Executable.Override {
				true => {
					let Some(Source) = &Executable.Source else {
						return Err(String::from(
							"executable override facts need a source path",
						));
					};

					if Source.trim().is_empty() {
						return Err(String::from(
							"executable override facts need a source path",
						));
					}

					(Some(Source.clone()), Some(true))
				},

				false => (None, None),
			};

			(
				Some(Executable_Metadata {
					Name:Executable.Name.clone(),

					Source,

					Override,

					SHA256:SHA256.clone(),
				}),

				Some(SHA256),
			)
		},

		None => (None, None),
	};

	let Node_Path = App_Root.join(&Facts.Node.Name);

	let Node_SHA256 = crate::Build::Package::Checksum::Hash_File(&Node_Path)
		.map_err(|Why| format!("hash node executable: {Why}"))?;

	let Node = Node_Metadata {
		Name:Facts.Node.Name.clone(),

		Source:Facts.Node.Source.clone(),

		Source_Version_Directory:Facts.Node.Source_Version_Directory.clone(),

		Version:Facts.Node.Version.clone(),

		SHA256:Node_SHA256,
	};

	let Plan_Record = Plan_Metadata::From_Plan(Plan);

	let Test = Facts.Test.clone();

	Ok(Package_Manifest {
		Schema:Schema_ID.to_string(),

		Created_At:Created_At.to_string(),

		Build_Kind:Facts.Build_Kind.clone(),

		Source:Facts.Source.clone(),

		Variant:Facts.Variant.clone(),

		Flavor:Facts.Flavor.clone(),

		Profile:Facts.Profile.clone(),

		Target:Facts.Target.clone(),

		Plan:Some(Plan_Record),

		Features:Plan.Features.clone(),

		Build_Info:None,

		Air_Features:Plan.Air_Features.clone(),

		Out_Dir:Plan.Out_Dir.clone(),

		Staging:Plan.Staging.clone(),

		Shell:Plan.Shell.clone(),

		Icon:Plan.Icon.clone(),

		Commands:Plan.Commands.clone(),

		Requires_Debug_REPL:Plan.Requires_Debug_REPL,

		Bundle_Mode:Plan.Bundle_Mode.clone(),

		Commit:Facts.Commit.clone(),

		Command:Facts.Command.clone(),

		Host:Facts.Host.clone(),

		Package_Root:Facts.Package_Root.clone(),

		App_Root:Facts.App_Root.clone(),

		Target_Dir:Facts.Target_Dir.clone(),

		Map_Kind:Facts.Map_Kind.clone(),

		Map:Facts.Map.clone(),

		Destinations:Facts.Destinations.clone(),

		Counts:Measured,

		Executable,

		Executable_SHA256,

		Node,

		HTTP_Entrypoint:Facts.HTTP_Entrypoint.clone(),

		HTTP_Entrypoint_Present:Facts.HTTP_Entrypoint_Present,

		Test:Test.clone(),

		Test_Build:Test,

		Notes:Facts.Notes.clone(),
	})
}

/// Write the manifest and checksum files of one built package.
pub fn Write_Manifest(Manifest:&Package_Manifest) -> Result<Outcome, String> {

	let Package_Root = PathBuf::from(&Manifest.Package_Root);

	let Text = Render_Manifest(Manifest)?;

	let Manifest_Path = Package_Root.join(Manifest_File);

	std::fs::write(&Manifest_Path, Text.as_bytes()).map_err(|Why| {
		format!("write manifest {}: {Why}", Manifest_Path.display())
	})?;

	let Manifest_SHA256 =
		crate::Build::Package::Checksum::Digest(Text.as_bytes());

	let Rows = crate::Build::Package::Checksum::Collect_Rows(&Package_Root)?;

	let Lines = crate::Build::Package::Checksum::Render_Lines(&Rows);

	let Sums_Path = Package_Root.join(Sums_File);

	std::fs::write(&Sums_Path, Lines.as_bytes()).map_err(|Why| {
		format!("write checksum file {}: {Why}", Sums_Path.display())
	})?;

	let Sums_SHA256 = crate::Build::Package::Checksum::Digest(Lines.as_bytes());

	Ok(Outcome {
		Manifest:Manifest.clone(),

		Manifest_SHA256,

		Sums_SHA256,

		Sums_Entries:Rows.len(),
	})
}

/// Render one manifest as canonical pretty JSON with a trailing newline.
pub fn Render_Manifest(Manifest:&Package_Manifest) -> Result<String, String> {

	let mut Text = serde_json::to_string_pretty(Manifest)
		.map_err(|Why| format!("render package manifest: {Why}"))?;

	Text.push('\n');

	Ok(Text)
}

use std::path::{Path, PathBuf};

use super::Schema::{
	Executable_Metadata,
	Manifest_File,
	Node_Metadata,
	Package_Facts,
	Package_Manifest,
	Plan_Metadata,
	Schema_ID,
	Sums_File,
};
