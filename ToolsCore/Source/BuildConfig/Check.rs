//! # ToolsCore::BuildConfig::Check: one public build-configuration checker leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `BuildConfig::Check` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// Check the build configuration invariants and return the shared report.
///
/// Registered as `build-config` by `Validate::Registry`.
pub fn Fn(Root: &Path) -> ::ValidateModel::Report::Report {
	use ::ValidateModel::Report::Report;

	let mut Report = Report::New("build-config");

	let CargoConfigText =
		match Hosted::Scan::File::Text(&Root.join(CARGO_CONFIG)) {
			Ok(Text) => Text,

			Err(Cause) => {
				Report.Error("readable .cargo/config.toml", &Cause.to_string());

				return Report;
			},
		};

	let ManifestText = match Hosted::Scan::File::Text(&Root.join(MANIFEST)) {
		Ok(Text) => Text,

		Err(Cause) => {
			Report.Error("readable Cargo.toml", &Cause.to_string());

			return Report;
		},
	};

	let CargoConfig: toml::Value = match toml::from_str(&CargoConfigText) {
		Ok(Value) => Value,

		Err(Cause) => {
			Report.Error("parse .cargo/config.toml", &Cause.to_string());

			return Report;
		},
	};

	let Manifest: toml::Value = match toml::from_str(&ManifestText) {
		Ok(Value) => Value,

		Err(Cause) => {
			Report.Error("parse Cargo.toml", &Cause.to_string());

			return Report;
		},
	};

	// ---- 1. Cargo config owns no release profile ----
	Report.Check(
		".cargo/config.toml defines no [profile.release] table",

		CargoConfig
			.get("profile")
			.and_then(|Each| Each.get("release"))
			.is_none(),

		"config profile keys override Cargo.toml; keep [profile.release] in the manifest only",
	);

	Report.Check(
		".cargo/config.toml defines no lto setting",
		!ContainsKey(&CargoConfig, "lto"),
		"lto must be decided in the manifest's [profile.release]",
	);

	let Build = CargoConfig.get("build");

	Report.Check(
		".cargo/config.toml bounds [build] jobs to an explicit positive worker count",

		Build
			.and_then(|Each| Each.get("jobs"))
			.and_then(|Each| Each.as_integer())
			.is_some_and(|Jobs| Jobs >= 1),

		"set an explicit bounded jobs value (or CARGO_BUILD_JOBS) so builds stay memory-aware and never oversubscribe the host",
	);

	Report.Check(
		".cargo/config.toml keeps target-dir = \"Target\"",
		Build
			.and_then(|Each| Each.get("target-dir"))
			.and_then(|Each| Each.as_str())
			== Some("Target"),
		"",
	);

	Report.Check(
		".cargo/config.toml keeps dev dependencies non-incremental",

		CargoConfig
		.get("profile")
		.and_then(|Each| Each.get("dev"))
		.and_then(|Each| Each.get("package"))
		.and_then(|Each| Each.get("*"))
		.and_then(|Each| Each.get("incremental"))
		.and_then(|Each| Each.as_bool()) == Some(false),

		"per-crate incremental state for third-party dependencies is the disk blow-up",
	);

	// ---- 1b. One workspace dev profile, one Store feature identity and the
	// binary dependency boundaries ----
	let Workspace_Members = Hosted::Workspace::Parse(&Manifest)
		.map(|Each| Each.Members)
		.unwrap_or_default();

	let Element_Configs_List = Element_Configs(Root, &Workspace_Members);

	Report.Check(
		"no Element owns a .cargo/config.toml profile table",
		Element_Configs_List.is_empty(),
		&format!(
			"the root config owns every [profile.dev.package.*] table; found {}",
			Element_Configs_List.join(", ")
		),
	);

	Report.Check(
		"root .cargo/config.toml owns the workspace hot-crate dev tables",

		!Hot_Packages(&CargoConfig).is_empty(),

		"declare the workspace hot set in the root config so every cargo invocation resolves the same unit fingerprints",
	);

	let Cargo_Projection_List = Cargo_Config_Projection_Violations(Root);

	Report.Check(
		"root .cargo/config.toml matches the TemplateCore CargoConfig Head/Tail owner",

		Cargo_Projection_List.is_empty(),

		&format!("{}", Cargo_Projection_List.join("; ")),
	);

	let Feature_Split_List = Feature_Split(Root, &Workspace_Members);

	Report.Check(
		"Store and Tabular declare no optional feature split",

		Feature_Split_List.is_empty(),

		&format!(
			"Store and Tabular compile once per profile for every binary; split found in: {}",

			Feature_Split_List.join("; ")
		),
	);

	let Boundary_List = Boundary_Violations(Root, &Workspace_Members);

	Report.Check(
		"binary crates keep the documented dependency boundaries",
		Boundary_List.is_empty(),
		&format!("{}", Boundary_List.join("; ")),
	);

	// ---- 1c. Mountain build script uses only the leaf composition ----
	let Mountain_Build_List = Mountain_Build_Dependencies(Root);

	Report.Check(
		"Mountain [build-dependencies] exclude Maintain and Rest",

		!Mountain_Build_List
			.iter()
			.any(|Each| Each == "Maintain" || Each == "Rest"),

		&format!(
			"Mountain build script must depend on the MountainComposition leaf, not Maintain/Rest; found: {}",

			Mountain_Build_List.join(", ")
		),
	);

	Report.Check(
		"Mountain [build-dependencies] use the MountainComposition leaf",
		Mountain_Build_List.iter().any(|Each| Each == "MountainComposition"),
		"declare MountainComposition in Element/Mountain [build-dependencies]",
	);

	let Mountain_Packages =
		Manifest_Dependency_Packages(Root, "Element/Mountain");

	Report.Check(
		"Mountain has no Maintain dependency",
		!Mountain_Packages.iter().any(|Each| Each == "Maintain"),
		&format!(
			"Mountain manifests must not depend on Maintain; found: {}",
			Mountain_Packages.join(", ")
		),
	);

	let Composition_Packages =
		Manifest_Dependency_Packages(Root, "Element/Mountain/Composition");

	Report.Check(
		"MountainComposition has no Maintain or Rest dependency",
		!Composition_Packages
			.iter()
			.any(|Each| Each == "Maintain" || Each == "Rest"),
		&format!(
			"MountainComposition must stay a leaf below Maintain/Rest; found: {}",
			Composition_Packages.join(", ")
		),
	);

	const Mountain_Build_Allowed: &[&str] = &[
		"Hosted",
		"MountainComposition",
		"Syntactic",
		"serde",
		"serde_json",
		"tauri-build",
	];

	let Outside: Vec<&str> = Mountain_Build_List
		.iter()
		.map(String::as_str)
		.filter(|Each| !Mountain_Build_Allowed.contains(Each))
		.collect();

	Report.Check(
		"Mountain [build-dependencies] stay within the leaf build closure",
		Outside.is_empty(),
		&format!(
			"unexpected Mountain build-dependency: {}",
			Outside.join(", ")
		),
	);

	let Watch_List = Build_Script_Watch_Violations(Root, &Workspace_Members);

	Report.Check(
		"build scripts and emitters watch only existing semantic inputs through Watch_Existing",

		Watch_List.is_empty(),

		&format!("{}", Watch_List.join("; ")),
	);

	let (Identity_Filtered, Identity_Detail) = Identity_Inventory_Guard(Root);

	Report.Check(
		"Identity inventory filters semantic entries and existing references",
		Identity_Filtered,
		&Identity_Detail,
	);

	let Workspace_Boundary_List =
		Workspace_Boundary_Violations(Root, &Workspace_Members);

	Report.Check(
		"workspace dependency, feature and profile boundaries hold",
		Workspace_Boundary_List.is_empty(),
		&format!("{}", Workspace_Boundary_List.join("; ")),
	);

	let Workspace_Graph_List =
		Workspace_Graph_Violations(Root, &Workspace_Members);

	Report.Check(
		"workspace members and internal dependency entries are complete",
		Workspace_Graph_List.is_empty(),
		&format!("{}", Workspace_Graph_List.join("; ")),
	);

	let Cache_List = Cache_Identity_Violations(Root);

	Report.Check(
		"stage, generator and cache keys use semantic identities only",
		Cache_List.is_empty(),
		&format!("{}", Cache_List.join("; ")),
	);

	let Cache_Layout_List = Cache_Layout_Violations(Root);

	Report.Check(
		"cache families resolve roots, limits and knobs through Hosted::Cache::Layout",

		Cache_Layout_List.is_empty(),

		&format!("{}", Cache_Layout_List.join("; ")),
	);

	let (Identity_Scoped, Identity_Scoped_Detail) = Identity_Scoped_Guard(Root);

	Report.Check(
		"Identity revision and dependency identity are package-scoped",
		Identity_Scoped,
		&Identity_Scoped_Detail,
	);

	// ---- 2. Manifest keeps the documented release profile ----
	let Release = Manifest.get("profile").and_then(|Each| Each.get("release"));

	let ReleaseBool = |Key: &str| -> Option<bool> {
		Release.and_then(|Each| Each.get(Key)).and_then(|Each| Each.as_bool())
	};

	let ReleaseInteger = |Key: &str| -> Option<i64> {
		Release
			.and_then(|Each| Each.get(Key))
			.and_then(|Each| Each.as_integer())
	};

	Report.Check(
		"Cargo.toml [profile.release] keeps lto = false (rustc thin_lto ICE workaround)",

		ReleaseBool("lto") == Some(false),

		"re-enable only with a toolchain that passes the release link and update this check",
	);

	Report.Check(
		"Cargo.toml [profile.release] keeps codegen-units = 1",
		ReleaseInteger("codegen-units") == Some(1),
		"",
	);

	Report.Check(
		"Cargo.toml [profile.release] keeps panic = \"abort\"",
		Release
			.and_then(|Each| Each.get("panic"))
			.and_then(|Each| Each.as_str())
			== Some("abort"),
		"",
	);

	Report.Check(
		"Cargo.toml [profile.release] keeps strip = true",
		ReleaseBool("strip") == Some(true),
		"",
	);

	// ---- 3. Tauri beforeBuildCommand is not run twice ----
	let OverridePath = Root.join(OVERRIDE);

	let TauriConfigPath = Root.join(TAURI_CONFIG);

	Report.Check(
		"Maintain TauriConfigOverride.rs exists",
		OverridePath.exists(),
		"",
	);

	Report.Check("Maintain Execute.rs exists", Root.join(EXECUTE).exists(), "");

	Report.Check(
		"Mountain tauri.conf.json exists",
		TauriConfigPath.exists(),
		"",
	);

	let Configs = crate::TauriConfig::Configs::Read(Root);

	let OverrideText = Configs.Override.clone().unwrap_or_default();

	let ExecuteText = Configs.Execute.clone().unwrap_or_default();

	let BlankCall = Hosted::Regex::Compile::Fn(
		r"Blank_Before_Build\s*\(\s*&mut\s+Config\s*\)",
	)
	.expect("blank call regex is valid");

	let BlankAssignment = Hosted::Regex::Compile::Fn(
		r#"Config\["build"\]\["beforeBuildCommand"\]\s*=\s*serde_json::json!\(""\)"#,
	)
	.expect("blank assignment regex is valid");

	Report.Check(
		"Maintain's Tauri override blanks build.beforeBuildCommand",

		BlankCall.is_match(&OverrideText)
			&& BlankAssignment.is_match(&OverrideText),

		"tauri-cli skips an empty HookCommand; without it the Sky turbo build runs twice per Tauri profile",
	);

	Report.Check(
		"Maintain's Execute stage still builds Sky pages before the Tauri CLI",

		Hosted::Regex::Compile::Fn(
		r#"(?s)"run".{0,80}"prepublishOnly".{0,120}"--filter=@codeeditorland/sky""#,
	)
	.expect("sky build regex is valid").is_match(&ExecuteText)
			&& ExecuteText.contains("Frontend::Run::Fn"),

		"blanking beforeBuildCommand is only safe while Maintain owns the one Sky build",
	);

	Report.Check(
		"tauri.conf.json still declares the tracked beforeBuildCommand Maintain overrides",

		Configs
		.BeforeBuildCommand()
		.map(|Each| !Each.trim().is_empty())
		.unwrap_or(false),

		"if the tracked hook is removed, delete the override and this check together",
	);

	Report
}


use super::Element_Configs::Fn as Element_Configs;
use super::Hot_Packages::Fn as Hot_Packages;
use super::Mountain_Build_Dependencies::Fn as Mountain_Build_Dependencies;
use super::Manifest_Dependency_Packages::Fn as Manifest_Dependency_Packages;
use super::Feature_Split::Fn as Feature_Split;
use super::Boundary_Violations::Fn as Boundary_Violations;
use super::Build_Script_Watch_Violations::Fn as Build_Script_Watch_Violations;
use super::Identity_Inventory_Guard::Fn as Identity_Inventory_Guard;
use super::Workspace_Boundary_Violations::Fn as Workspace_Boundary_Violations;
use super::Cache_Identity_Violations::Fn as Cache_Identity_Violations;
use super::Cache_Layout_Violations::Fn as Cache_Layout_Violations;
use super::Identity_Scoped_Guard::Fn as Identity_Scoped_Guard;
use super::Workspace_Graph_Violations::Fn as Workspace_Graph_Violations;
use super::Cargo_Config_Projection_Violations::Fn as Cargo_Config_Projection_Violations;
use super::ContainsKey::Fn as ContainsKey;
use super::Cargo_Config::Const as CARGO_CONFIG;
use super::Manifest::Const as MANIFEST;
use super::Tauri_Config::Const as TAURI_CONFIG;
use super::Override::Const as OVERRIDE;
use super::Execute::Const as EXECUTE;

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
