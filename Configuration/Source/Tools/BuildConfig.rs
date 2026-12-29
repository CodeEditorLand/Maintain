//! # Tools::BuildConfig: Land's Cargo and Tauri build configuration invariants
//!
//! ## Contract
//!
//! - `.cargo/config.toml` owns no `[profile.release]` table and no `lto`
//!   setting (Cargo config profile keys would silently override the manifest).
//! - `.cargo/config.toml` bounds `[build] jobs` to an explicit positive worker
//!   count (memory-aware bounded parallelism; never unbounded auto-detection
//!   and never an oversized hardcode), keeps `target-dir = "Target"` and keeps
//!   `[profile.dev.package."*"] incremental = false`.
//! - `Cargo.toml` `[profile.release]` keeps `lto = false`, `codegen-units = 1`,
//!   `panic = "abort"` and `strip = true`.
//! - Maintain's Tauri `--config` override blanks `build.beforeBuildCommand`,
//!   the Execute stage still runs the one Sky `prepublishOnly --filter=
//!   @codeeditorland/sky --force` build before the Tauri CLI, and the tracked
//!   `tauri.conf.json` still declares a non-empty hook Maintain overrides.
//! - `Check(Root) -> Validate::Report::Report` (registered as `build-config`).
//!
//! ## Limits
//!
//! - Reads TOML with `toml` and JSON with `serde_json`; writes nothing and
//!   needs no cargo/Node build.
//!
//! Because: these invariants are easy to break silently and expensive to
//! discover in a full matrix rebuild.

use std::path::Path;

/// The Cargo config path.
const CARGO_CONFIG:&str = ".cargo/config.toml";

/// The workspace manifest path.
const MANIFEST:&str = "Cargo.toml";

/// The tracked Tauri config path.
const TAURI_CONFIG:&str = crate::Tools::TauriConfig::BASE;

/// The Maintain Tauri config override source.
const OVERRIDE:&str = crate::Tools::TauriConfig::OVERRIDE_SOURCE;

/// The Maintain Execute stage source.
const EXECUTE:&str = crate::Tools::TauriConfig::EXECUTE_SOURCE;

/// Check the build configuration invariants and return the shared report.
///
/// Registered as `build-config` by `Validate::Registry`.
pub fn Check(Root:&Path) -> crate::Validate::Report::Report {
	use crate::Validate::Report::Report;

	let mut Report = Report::New("build-config");

	let CargoConfigText = match std::fs::read_to_string(Root.join(CARGO_CONFIG))
	{
		Ok(Text) => Text,

		Err(Cause) => {
			Report.Error("readable .cargo/config.toml", &Cause.to_string());

			return Report;
		},
	};

	let ManifestText = match std::fs::read_to_string(Root.join(MANIFEST)) {
		Ok(Text) => Text,

		Err(Cause) => {
			Report.Error("readable Cargo.toml", &Cause.to_string());

			return Report;
		},
	};

	let CargoConfig:toml::Value = match toml::from_str(&CargoConfigText) {
		Ok(Value) => Value,

		Err(Cause) => {
			Report.Error("parse .cargo/config.toml", &Cause.to_string());

			return Report;
		},
	};

	let Manifest:toml::Value = match toml::from_str(&ManifestText) {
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

	// ---- 2. Manifest keeps the documented release profile ----
	let Release = Manifest.get("profile").and_then(|Each| Each.get("release"));

	let ReleaseBool = |Key:&str| -> Option<bool> {
		Release.and_then(|Each| Each.get(Key)).and_then(|Each| Each.as_bool())
	};

	let ReleaseInteger = |Key:&str| -> Option<i64> {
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

	let Configs = crate::Tools::TauriConfig::Configs::Read(Root);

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

/// Whether `Value` has a table key `Key` anywhere below it.
fn ContainsKey(Value:&toml::Value, Key:&str) -> bool {
	match Value {
		toml::Value::Table(Table) => {
			Table.iter().any(|(Name, Child)| {
				Name.as_str() == Key || ContainsKey(Child, Key)
			})
		},

		toml::Value::Array(Items) => {
			Items.iter().any(|Child| ContainsKey(Child, Key))
		},

		_ => false,
	}
}

/// Print the standalone `Tools BuildConfig` report and return its exit code.
pub fn Run(Root:&Path) -> i32 {
	let Report = Check(Root);

	let mut Passed = 0usize;

	let mut Failed = 0usize;

	for Result in &Report.Results {
		if Result.Level == crate::Validate::Report::Level::Pass {
			Passed += 1;

			println!("PASS {}", Result.Check);
		}
	}

	for Result in &Report.Results {
		if Result.Level == crate::Validate::Report::Level::Error {
			Failed += 1;

			if Result.Detail.is_empty() {
				eprintln!("FAIL {}", Result.Check);
			} else {
				eprintln!("FAIL {} :: {}", Result.Check, Result.Detail);
			}
		}
	}

	println!("\n{Passed} passed, {Failed} failed");

	match Failed {
		0 => 0,

		_ => 1,
	}
}

#[cfg(test)]
#[path = "BuildConfig/Tests.rs"]
mod Tests;
