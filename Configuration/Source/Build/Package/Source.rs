//! # Build::Package::Source: derive the typed package source from the plan
//!
//! ## Contract
//!
//! - `Derive(Root, Plan, Environment, Request) -> Result<Package_Source,
//!   String>`: resolve the one typed package source from the canonical
//!   `Build::Resolution::Plan` and the resolved build environment: `profile`,
//!   `source` (from `plan.shell`), `variant` and `flavor` (from the three
//!   `plan.staging` segments), `target` (from `plan.cargoProfile`), `command`
//!   (first canonical plan command), `commit` (`git rev-parse HEAD` through
//!   `Runtime::Command::Run`, falling back to the product document commit and
//!   then `dev`), the host label, package/app/target roots,
//!   `mapKind`/`map`/`destinations` (Tauri resource map from
//!   `Build::Resolution::Host::Resolve` with the same environment and workbench
//!   route the Tauri configuration override uses; empty for Rest trees), the
//!   executable facts and copy path (Tauri only; `Request.Exe_Path` records an
//!   override), the node facts (`Build::Contract::Target::Node::{Resolve,
//!   Executable}`; version from `Element/SideCar/Cache.json`, falling back to
//!   the executable's `--version`), and the HTTP entrypoint candidate.
//! - `Host_Label() -> String`: the portable host directory name (`win-x64`,
//!   `linux-x64`, `mac-arm64`, with the other supported host labels).
//! - `Package_Root` defaults to `<BuiltRoot>/<Host>/<Plan.Staging>`;
//!   `BuiltRoot` defaults to `<Root>/built`.
//! - `MUST` refuse a staging path that is not `<Preset>/<Icon>/<Profile>` and a
//!   plan shell that is not a known build shell.
//! - `MUST` read every package fact from its existing owner: the plan, the host
//!   resource resolver, the target Node owner, the product document and the
//!   command runner. This module owns no profile, feature, resource or Node
//!   table.
//!
//! ## Limits
//!
//! - Test-build evidence (`buildKind = test`, `Test_Metadata`) has no in-repo
//!   producer yet; product packages are derived with `test: null`.
//! - Does not touch the filesystem beyond reading the cache, the product
//!   document and the host Node resolution; `Copy` owns materialization.

/// The portable host directory label for the current host.
pub fn Host_Label() -> String {
	let Label = match (std::env::consts::OS, std::env::consts::ARCH) {
		("windows", "x86_64") => "win-x64",

		("windows", "aarch64") => "win-arm64",

		("linux", "x86_64") => "linux-x64",

		("linux", "aarch64") => "linux-arm64",

		("macos", "aarch64") => "mac-arm64",

		("macos", "x86_64") => "mac-x64",

		(OS, Architecture) => {
			return format!("{OS}-{Architecture}");
		},
	};

	Label.to_string()
}

/// Derive the typed package source for one canonical plan.
pub fn Derive(
	Root:&Path,

	Plan:&crate::Build::Resolution::Plan::Struct,

	Environment:&HashMap<String, String>,

	Request:&crate::Build::Package::Stage::Request,
) -> Result<Package_Source, String> {
	if Plan.Profile.trim().is_empty() {
		return Err(String::from("package plan profile is empty"));
	}

	let Segments:Vec<&str> = Plan.Staging.split('/').collect();

	if Segments.len() != 3 || Segments.iter().any(|Each| Each.is_empty()) {
		return Err(format!(
			"canonical plan staging '{}' is not <Preset>/<Icon>/<Profile>",
			Plan.Staging
		));
	}

	let Variant = Segments[0].to_string();

	let Flavor = Segments[1].to_string();

	let Expected_Source = match Plan.Shell.as_str() {
		"Tauri" | "Electron" => "Tauri",

		"Browser" | "Node" => "Rest",

		Other => {
			return Err(format!(
				"package plan shell '{Other}' is not a known build shell"
			));
		},
	};

	let Target = match Plan.Cargo_Profile.as_str() {
		"dev" => "debug",

		_ => "release",
	}
	.to_string();

	let Command = Plan.Commands.first().cloned().unwrap_or_default();

	let Commit = Commit_Of(Root);

	let Host = Host_Label();

	let Built_Root = match &Request.Built_Root {
		Some(Path) if Path.is_absolute() => Path.clone(),

		Some(Path) => Root.join(Path),

		None => Root.join("built"),
	};

	let Package_Root = match &Request.Package_Root {
		Some(Path) if Path.is_absolute() => Path.clone(),

		Some(Path) => Root.join(Path),

		None => Built_Root.join(&Host).join(&Plan.Staging),
	};

	let App_Root = Package_Root.join("app");

	let Target_Dir = Root.join(&Plan.Out_Dir);

	let Triple = crate::Build::Contract::Target::Detect::Fn()
		.map_err(|Why| format!("detect target triple: {Why}"))?;

	let Requested_Node = Environment
		.get("NODE_VERSION")
		.map(|Each| Each.trim().to_string())
		.filter(|Each| !Each.is_empty());

	let Major = crate::Build::Contract::Target::Node::Resolve::Fn(
		Root,
		&Triple,
		Requested_Node.as_deref(),
	)
	.map_err(|Why| format!("resolve package node runtime: {Why}"))?;

	let Node_Executable = crate::Build::Contract::Target::Node::Executable::Fn(
		Root, &Triple, &Major,
	);

	let Node_Name = Node_Executable
		.file_name()
		.map(|Each| Each.to_string_lossy().into_owned())
		.filter(|Each| !Each.is_empty())
		.ok_or_else(|| {
			format!(
				"node executable path {} has no file name",
				Node_Executable.display()
			)
		})?;

	let Node_Version = Node_Version(Root, &Triple, &Major, &Node_Executable)?;

	let Node = Node_Facts {
		Name:Node_Name,

		Source:Node_Executable.display().to_string(),

		Source_Version_Directory:Node_Executable
			.parent()
			.map(|Each| Each.display().to_string())
			.unwrap_or_default(),

		Version:Node_Version,
	};

	let (Executable, Executable_Path, Map, Map_Kind, Destinations) =
		match Expected_Source {
			"Tauri" => {
				let Binary_Name =
					Compositional::Environment::Manifest::Binary_Name::Fn(
						&Root.join("Element/Mountain/Cargo.toml"),
					)
					.unwrap_or_else(|| String::from("Mountain"));

				let Binary =
					format!("{Binary_Name}{}", std::env::consts::EXE_SUFFIX);

				let (Name, Override, Source, Executable_Path) = match &Request
					.Exe_Path
				{
					Some(Path) => {
						let Name = Path
							.file_name()
							.map(|Each| Each.to_string_lossy().into_owned())
							.filter(|Each| !Each.is_empty())
							.unwrap_or_else(|| Binary.clone());

						(
							Name,
							true,
							Some(Path.display().to_string()),
							Some(Path.display().to_string()),
						)
					},

					None => {
						(
							Binary.clone(),
							false,
							None,
							Some(
								Target_Dir.join(&Binary).display().to_string(),
							),
						)
					},
				};

				let Workbench_Route =
					crate::Build::Resolution::Host::Workbench_Route::Fn(
						&Binary_Name,
					);

				let mut Merged:bbtree::unsync::BBTreeMap<String, String> =
					Default::default();

				for Key in
					["TierSchemeAssets", "Variant", "Product", "LandPreset"]
				{
					if let Some(Value) = Environment.get(Key) {
						let _ = Merged.insert(String::from(Key), Value.clone());
					}
				}

				let Resolution = crate::Build::Resolution::Host::Resolve::Fn(
					&Merged,
					&Workbench_Route,
				)
				.map_err(|Why| {
					format!("resolve package host resources: {Why}")
				})?;

				let mut Resources = serde_json::Map::new();

				let mut Destinations:Vec<String> = Vec::new();

				for (Key, To) in Resolution.Resources {
					Destinations.push(To.clone());

					Resources.insert(Key, serde_json::Value::String(To));
				}

				Destinations.sort();

				Destinations.dedup();

				(
					Some(Executable_Facts { Name, Override, Source }),
					Executable_Path,
					serde_json::Value::Object(Resources),
					String::from("tauriResources"),
					Destinations,
				)
			},

			_ => {
				(
					None,
					None,
					serde_json::Value::Object(serde_json::Map::new()),
					String::from("restTree"),
					Vec::new(),
				)
			},
		};

	let HTTP_Entrypoint = match Expected_Source {
		"Rest" => Some(String::from("serve.js")),

		_ => {
			let Entry = crate::Build::Resolution::Host::Server_Entry::Fn();

			match Entry.is_empty()
				|| !Destinations.iter().any(|Each| Each == &Entry)
			{
				true => None,

				false => Some(Entry),
			}
		},
	};

	Ok(Package_Source {
		Land_Root:Root.display().to_string(),

		Build_Kind:String::from("product"),

		Source:Expected_Source.to_string(),

		Variant,

		Flavor,

		Profile:Plan.Profile.clone(),

		Target,

		Commit,

		Command,

		Host,

		Package_Root:Package_Root.display().to_string(),

		App_Root:App_Root.display().to_string(),

		Target_Dir:Target_Dir.display().to_string(),

		Map_Kind,

		Map,

		Destinations,

		Executable,

		Executable_Path,

		Node,

		HTTP_Entrypoint,

		HTTP_Entrypoint_Present:false,

		Test:None,

		Notes:Vec::new(),
	})
}

/// The source commit: `git rev-parse HEAD` through the shared command runner,
/// the product document `commit` when git is unavailable, then `dev`.
fn Commit_Of(Root:&Path) -> String {
	let Root_Text = Root.display().to_string();

	if let Ok(Outcome) = crate::Runtime::Command::Run::Fn(
		"git",
		&["-C", Root_Text.as_str(), "rev-parse", "HEAD"],
		Root,
	) {
		if Outcome.Code == 0 {
			let Text = Outcome.Stdout.trim();

			if !Text.is_empty() {
				return Text.to_string();
			}
		}
	}

	if let Ok(Document) = crate::Codegen::Product::Read::Fn(Root) {
		if let Some(Commit) =
			Document.Data.get("commit").and_then(serde_json::Value::as_str)
		{
			let Commit = Commit.trim();

			if !Commit.is_empty() {
				return Commit.to_string();
			}
		}
	}

	String::from("dev")
}

/// The Node version label from `Element/SideCar/Cache.json`, falling back to
/// the executable's own `--version` through the shared command runner.
fn Node_Version(
	Root:&Path,

	Triple:&str,

	Major:&str,

	Executable:&Path,
) -> Result<String, String> {
	let Cache = Root.join("Element/SideCar/Cache.json");

	if let Ok(Text) = std::fs::read_to_string(&Cache) {
		let Cache_Text = Cache.display().to_string();

		if let Ok(Entries) =
			crate::Derive::Runtime::Extract::Fn(&Text, &Cache_Text)
		{
			if let Ok(Major_Number) = Major.parse::<u32>() {
				if let Some(Entry) = Entries.iter().find(|Each| {
					Each.Arch == Triple && Each.Major == Major_Number
				}) {
					let Version = Entry.Version.trim();

					if !Version.is_empty() {
						return Ok(match Version.starts_with('v') {
							true => Version.to_string(),

							false => format!("v{Version}"),
						});
					}
				}
			}
		}
	}

	let Program = Executable.display().to_string();

	match crate::Runtime::Command::Run::Fn(&Program, &["--version"], Root) {
		Ok(Outcome)
			if Outcome.Code == 0 && !Outcome.Stdout.trim().is_empty() =>
		{
			Ok(Outcome.Stdout.trim().to_string())
		},

		Ok(Outcome) => {
			Err(format!(
				"node executable {} reported no version (exit {})",
				Executable.display(),
				Outcome.Code
			))
		},

		Err(Why) => {
			Err(format!(
				"run node executable {} for its version: {Why}",
				Executable.display()
			))
		},
	}
}

use std::{collections::HashMap, path::Path};

use super::Schema::{Executable_Facts, Node_Facts, Package_Source};
