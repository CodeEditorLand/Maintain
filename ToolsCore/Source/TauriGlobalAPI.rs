//! # ToolsCore::TauriGlobalAPI: the lazy Tauri global API policy
//!
//! ## Contract
//!
//! - The matrix-used Mountain base config and the production config disable
//!   `app.withGlobalTauri`; `TauriConfigOverride.rs` never emits
//!   `withGlobalTauri`/`with_global_tauri`.
//! - The Store host template binds every Tauri port through
//!   `globalThis.__LAND_HOST__?.<Port>` and names no `__TAURI__` global.
//! - Every authored runtime TS/JS file that mentions `__TAURI__` is either the
//!   debug-only `TauriDiag.ts` diagnostic or also carries an
//!   `__TAURI_INTERNALS__` / `@tauri-apps/api` fallback.
//! - The authored-source walk selects runtime TS/JS/Astro suffixes through the
//!   shared `Hosted::Scan::Policies::Extension_Policy::Client_Runtime_Source`
//!   policy; roots, skip directories, `.d.ts` filtering and the fallback check
//!   stay local.
//! - Prints the eager payload (core global bundle plus registered plugin global
//!   API scripts) that is no longer injected per main-frame document.
//! - `Check(Root) -> ValidateModel::Report::Report` (registered as
//!   `tauri-global-api`).
//!
//! ## Limits
//!
//! - Static text/JSON inspection only; writes nothing and needs no
//!   cargo/WebView.
//!
//! Because: eagerly injecting the global API into every main-frame document is
//! a startup cost Land deliberately removed; these invariants keep it removed.

use std::path::{Path, PathBuf};

/// Source roots walked for `__TAURI__` references.
pub const SOURCE_ROOTS: &[&str] = &[
	"Element/Sky/Source",
	"Element/Wind/Source",
	"Element/Rest/Configuration/Source",
	"Element/Cocoon/Source",
	"Element/Common/Source",
	"Element/Worker/Source",
	"Element/Mountain/Configuration/Source",
	"Element/Maintain/Configuration/Source",
	"Element/Maintain/Generator/Source",
	"Element/Maintain/Runtime/Source",
	"Element/Maintain/CodegenEngine/Source",
	"Element/Maintain/CodegenOutput/Source",
	"Element/Maintain/CodegenProduct/Source",
	"Element/Maintain/CodegenSync/Source",
	"Element/Maintain/CodegenContract/Source",
	"Element/Maintain/CodegenDTO/Source",
	"Element/Maintain/CodegenDTOModel/Source",
	"Element/Maintain/CodegenTier/Source",
	"Element/Maintain/CodegenTransport/Source",
	"Element/Maintain/CodegenDiagnosticRegistry/Source",
	"Element/Maintain/CodegenDirectoryFence/Source",
	"Element/Maintain/CodegenEndpoint/Source",
	"Element/Maintain/CodegenEnvironmentDescriptor/Source",
	"Element/Maintain/CodegenEnvironmentRegistry/Source",
	"Element/Maintain/CodegenIdentity/Source",
	"Element/Maintain/CodegenLanguageFeatureSurface/Source",
	"Element/Maintain/CodegenMainThreadProtocol/Source",
	"Element/Maintain/CodegenObjectOwnership/Source",
	"Element/Maintain/CodegenPathLayout/Source",
	"Element/Maintain/CodegenProtocol/Source",
	"Element/Maintain/CodegenReverse/Source",
	"Element/Maintain/CodegenServices/Source",
	"Element/Maintain/CodegenSkyBridgeAdapters/Source",
	"Element/Maintain/CodegenTransport/Source",
	"Element/Maintain/CodegenTerminalRegistry/Source",
	"Element/Maintain/CodegenURISchemeRegistry/Source",
	"Element/Maintain/CodegenValueConverters/Source",
	"Element/Maintain/FeatureCore/Source",
	"Element/Maintain/Knowledge/Source",
];

/// Directories skipped by the authored-source walk.
const SKIPPED_DIRS: &[&str] = &[
	"node_modules",
	"Target",
	"target",
	".git",
	"Documentation",
	"Generated",
	"dist",
	"out",
];

/// The Store host template path.
pub const STORE_TEMPLATE: &str = "Substrate/Store/Source/Interface/Host/Declaration/Template/Defaults_Decl.rs";

/// The Maintain Tauri config override source.
pub const TAURI_CONFIG_OVERRIDE: &str = "Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/TauriConfigOverride.rs";

/// The Tauri port names the Store host template must bind.
const PORTS: &[&str] = &[
	"Invoke",
	"OpenWindow",
	"ReadFile",
	"WriteFile",
	"ShowDialog",
	"Clipboard",
	"Emit",
	"Listen",
	"Path",
	"Env",
	"Exit",
];

/// The only authored file allowed to mention `__TAURI__` without a fallback.
const DIAGNOSTIC_ONLY: &str = "Element/Mountain/Configuration/Source/Binary/Build/Builder/WindowBuild/TauriDiag.ts";

/// Check the lazy Tauri global API policy and return the shared report.
///
/// Registered as `tauri-global-api` by `Validate::Registry`.
pub fn Check(Root: &Path) -> ::ValidateModel::Report::Report {
	use ::ValidateModel::Report::Report;

	let mut Report = Report::New("tauri-global-api");

	let TauriRoot = Root.join("Dependency/Tauri/Dependency/Tauri");

	let PluginsRoot =
		Root.join("Dependency/Tauri/Dependency/PluginsWorkspace/plugins");

	let MountainRoot = Root.join("Element/Mountain");

	// ---- 1. Config flags ----
	let Configs = crate::TauriConfig::Configs::Read(Root);

	for (Name, Config) in [
		("tauri.conf.json", Configs.Base.as_ref()),
		("tauri.conf.prod.json", Configs.Prod.as_ref()),
	] {
		let Some(Config) = Config else {
			Report
				.Error(&format!("{Name}: readable JSON"), "missing or invalid");

			continue;
		};

		let Value = Config.pointer("/app/withGlobalTauri");

		let IsFalse = Value == Some(&serde_json::Value::Bool(false));

		Report.Check(
			&format!("{Name}: app.withGlobalTauri is false"),
			IsFalse,
			&format!(
				"got {}",
				Value
					.map(|Each| Each.to_string())
					.unwrap_or_else(|| "undefined".to_string())
			),
		);
	}

	let OverrideSource = Configs.Override.clone().unwrap_or_default();

	Report.Check(
		"TauriConfigOverride does not emit withGlobalTauri",
		!OverrideSource.contains("withGlobalTauri")
			&& !OverrideSource.contains("with_global_tauri"),
		"",
	);

	// ---- 2. Store host template bindings ----
	let TemplateSource = Hosted::Scan::File::Text(&Root.join(STORE_TEMPLATE))
		.map(|Text| Text.to_string())
		.unwrap_or_default();

	Report.Check(
		"Store host template names no __TAURI__ global",
		!TemplateSource.contains("__TAURI__"),
		"",
	);

	Report.Check(
		"Store host template names no globalThis.__TAURI",
		!TemplateSource.contains("globalThis.__TAURI"),
		"",
	);

	for Port in PORTS {
		Report.Check(
			&format!("Store host template binds {Port} to __LAND_HOST__"),
			TemplateSource.contains(&format!(
				"String::from(\"{Port}=globalThis.__LAND_HOST__?.{Port}\")"
			)),
			"",
		);
	}

	// ---- 3. Authored runtime fallbacks ----
	let DiagnosticOnly = Root.join(DIAGNOSTIC_ONLY);

	let mut Mentions: Vec<String> = Vec::new();

	for SourceRoot in SOURCE_ROOTS {
		let mut Files: Vec<PathBuf> = Vec::new();

		Walk(&Root.join(SourceRoot), &mut Files);

		Files.sort();

		for File in Files {
			let Ok(Text) = Hosted::Scan::File::Text(&File) else {
				continue;
			};

			if !Text.contains("__TAURI__") {
				continue;
			}

			let Relative = Hosted::Path::Relative_Or::Fn(Root, &File);

			Mentions.push(Relative.clone());

			if File == DiagnosticOnly {
				continue;
			}

			let HasFallback = Text.contains("__TAURI_INTERNALS__")
				|| Text.contains("@tauri-apps/api");

			Report.Check(
				&format!("fallback present: {Relative}"),
				HasFallback,
				"references __TAURI__ without __TAURI_INTERNALS__ or @tauri-apps/api",
			);
		}
	}

	Report.Check(
		"authored sources still inspected",
		!Mentions.is_empty(),
		"no __TAURI__ references found; walker may be misconfigured",
	);

	// ---- 4. Expected eager payload savings ----
	let RegisteredPlugins = ["dialog", "fs", "log"];

	let mut Files = vec![
		TauriRoot
			.join("crates")
			.join("tauri")
			.join("scripts")
			.join("bundle.global.js"),
	];

	for Name in RegisteredPlugins {
		Files.push(PluginsRoot.join(Name).join("api-iife.js"));
	}

	let mut Total = 0u64;

	for File in &Files {
		let Relative = Hosted::Path::Relative_Or::Fn(Root, File);

		match std::fs::metadata(File) {
			Ok(Metadata) => {
				let Bytes = Metadata.len();

				Total += Bytes;

				Report.Info(&format!("EAGER {Bytes:>6} B  {Relative}"), "");
			},

			Err(_) => {
				Report.Error(&format!("payload asset exists: {Relative}"), "");
			},
		}
	}

	Report.Info(
		&format!(
			"EAGER {Total:>6} B  total no longer injected per main-frame document"
		),
		"",
	);

	Report
}

/// Read and parse one JSON file, returning a rendered error on failure.
fn ReadJSON(Path: &Path) -> Result<serde_json::Value, String> {
	let Parsed =
		Hosted::Scan::File::Parsed::<Result<serde_json::Value, String>>(
			"tauri-global-api-json",
			Path,
			|Text| {
				serde_json::from_str(Text).map_err(|Cause| {
					format!("{}: invalid JSON ({Cause})", Path.display())
				})
			},
		)
		.map_err(|Cause| format!("{}: {Cause}", Path.display()))?;

	match Parsed.as_ref() {
		Ok(Value) => Ok(Value.clone()),

		Err(Why) => Err(Why.clone()),
	}
}

/// Recursively collect authored runtime script files below `Directory` through
/// the shared `Hosted::Scan::Files` walker (links followed, runtime suffixes
/// from `Extension_Policy::Client_Runtime_Source`, and skipped directory names
/// as authored).
fn Walk(Directory: &Path, Found: &mut Vec<PathBuf>) {
	let Skip_File = |Name: &str| Name.ends_with(".d.ts");

	let Options = Hosted::Scan::Options::ScanOptionsRow {
		Extensions: &[],

		Suffixes:
			Hosted::Scan::Policies::Extension_Policy::Client_Runtime_Source
				.Suffixes(),

		Skip_Directories: SKIPPED_DIRS,

		Skip_Directory_Prefix: &[],

		Skip_File: Some(&Skip_File),

		Excluded: &[],

		Root: None,

		Max_Bytes: None,

		Follow_Links: true,

		Refuse_Errors: false,
	};

	Found.extend(Hosted::Scan::Files::Fn(Directory, &Options));
}

/// Print the standalone `Tools TauriGlobalAPI` report and return its exit code.
pub fn Run(Root: &Path) -> i32 {
	let Report = Check(Root);

	for Result in &Report.Results {
		if Result.Level == ::ValidateModel::Report::Level::Info {
			println!("{}", Result.Check);
		}
	}

	let mut Passed = 0usize;

	let mut Failed = 0usize;

	for Result in &Report.Results {
		match Result.Level {
			::ValidateModel::Report::Level::Pass => {
				Passed += 1;

				println!("PASS {}", Result.Check);
			},

			::ValidateModel::Report::Level::Error => {
				Failed += 1;

				if Result.Detail.is_empty() {
					println!("FAIL {}", Result.Check);
				} else {
					println!("FAIL {} :: {}", Result.Check, Result.Detail);
				}
			},

			_ => {},
		}
	}

	println!("\n{Passed} passed, {Failed} failed");

	match Failed {
		0 => 0,

		_ => 1,
	}
}

#[cfg(test)]
mod Tests;
