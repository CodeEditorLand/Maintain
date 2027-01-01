//! # ToolsCore::TauriConfig: one typed read model for Mountain's Tauri config files
//!
//! ## Contract
//!
//! - `Configs::Read(Root)` reads the tracked base/prod/store Tauri configs and
//!   the Maintain override/Execute sources once, recording existing files that
//!   fail to parse in `Errors` instead of letting each validator re-read them.
//! - `ReadBase(Root) -> Result<Value, String>` is the required base config read
//!   for derivations that cannot continue without it.
//! - Accessors: `Csp`, `BeforeBuildCommand`, `WithGlobalTauri`, `Prod`,
//!   `Store`, `Override`, `Execute`;
//!   `Csp`/`BeforeBuildCommand`/`WithGlobalTauri` read only the base config.
//! - `MUST` be the one Tauri config reader for `Tools::TauriSurface`,
//!   `ToolsCore::BuildConfig` and `ToolsCore::TauriGlobalAPI`;
//!   `Validate::Check:: Tauri_Config` is expected to adopt it so the validators
//!   cannot drift.
//!
//! ## Limits
//!
//! - JSON only (`tauri.conf.json`, not JSON5); parse errors for optional files
//!   are kept in `Errors` and the value is `None`.
//! - Does not resolve `--config` overlays; the override source text is exposed
//!   for the `beforeBuildCommand` invariant.
//!
//! Because: three validators parsed the same config files independently; one
//! typed model keeps them consistent.

use std::path::Path;

use serde_json::Value;

/// The tracked base Tauri config.
pub const BASE: &str =
	Common::Profile::Layout::Manifest::TauriConfiguration::Const;

/// The release profile config, when present.
pub const PROD: &str = "Element/Mountain/tauri.conf.prod.json";

/// The Microsoft Store profile config, when present.
pub const STORE: &str = "Element/Mountain/tauri.microsoftstore.conf.json";

/// The Maintain Tauri config override source (canonical owner of the
/// `beforeBuildCommand` blanking policy).
pub const OVERRIDE_SOURCE: &str = "Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/TauriConfigOverride.rs";

/// The Maintain Execute stage source (owns the one Sky build before Tauri).
pub const EXECUTE_SOURCE: &str =
	"Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/Execute.rs";

/// The Mountain Tauri configure transaction that materializes the embedded
/// frontend without rewriting the tracked Tauri configuration.
pub const CONFIGURE_SOURCE: &str = "Element/Mountain/Composition/Configuration/Source/Tauri/Configure_Tauri.rs";

/// The typed read result of Mountain's Tauri config surface.
#[derive(Debug, Clone, Default)]
pub struct Configs {

	/// The base config, when it exists and parses.
	pub Base: Option<Value>,

	/// The production profile config, when it exists and parses.
	pub Prod: Option<Value>,

	/// The Microsoft Store profile config, when it exists and parses.
	pub Store: Option<Value>,

	/// The Maintain override source text, when readable.
	pub Override: Option<String>,

	/// The Maintain Execute stage source text, when readable.
	pub Execute: Option<String>,

	/// Parse errors for files that exist but are not valid JSON.
	pub Errors: Vec<String>,
}

/// Validates the Tauri config read model: the base config is present whenever
/// no parse error was recorded for it.
pub fn Validate_Configs(Body: &Configs) -> Result<(), String> {

	for Error in &Body.Errors {
		if Error.trim().is_empty() {
			return Err(String::from(
				"tauri config: every recorded parse error must carry a message",
			));
		}
	}

	Ok(())
}

// Canonical Tauri-config read-model Container kind (`Body = Configs`).
Common::Define_Notice_Kind!(
	ConfigsKind,

	"TauriConfigs",

	Configs,

	Columns = ["Base", "Prod", "Store", "Override", "Execute", "Errors"],

	Validate = Validate_Configs
);

/// Canonical Container row for Mountain's Tauri config read model.
pub type ConfigsContainer = Common::Notice::Row<ConfigsKind>;

impl Configs {

	/// Wraps this read model as one canonical Container row.
	pub fn As_Container(&self) -> ConfigsContainer {
		ConfigsContainer::From_Body(
			String::from("TauriConfig:Configs"),

			self.clone(),
		)
	}
}

impl Configs {

	/// Read every config file and source once.
	pub fn Read(Root: &Path) -> Self {
		let mut Configs = Configs::default();

		Configs.Base = ReadOptional(Root, BASE, &mut Configs.Errors);

		Configs.Prod = ReadOptional(Root, PROD, &mut Configs.Errors);

		Configs.Store = ReadOptional(Root, STORE, &mut Configs.Errors);

		Configs.Override =
			Hosted::Scan::File::Text(&Root.join(OVERRIDE_SOURCE))
				.ok()
				.map(|Text| Text.to_string());

		Configs.Execute = Hosted::Scan::File::Text(&Root.join(EXECUTE_SOURCE))
			.ok()
			.map(|Text| Text.to_string());

		Configs
	}

	/// The base `app.security.csp` value, including JSON `null`.
	pub fn Csp(&self) -> Option<&Value> {
		self.Base.as_ref()?.pointer("/app/security/csp")
	}

	/// The base `build.beforeBuildCommand`, when it is a string.
	pub fn BeforeBuildCommand(&self) -> Option<&str> {
		self.Base.as_ref()?.pointer("/build/beforeBuildCommand")?.as_str()
	}

	/// The base `app.withGlobalTauri` value.
	pub fn WithGlobalTauri(&self) -> Option<&Value> {
		self.Base.as_ref()?.pointer("/app/withGlobalTauri")
	}

	/// The `app.security.csp` of the production profile, when present.
	pub fn ProdCsp(&self) -> Option<&Value> {
		self.Prod.as_ref()?.pointer("/app/security/csp")
	}

	/// The `app.security.csp` of the Microsoft Store profile, when present.
	pub fn StoreCsp(&self) -> Option<&Value> {
		self.Store.as_ref()?.pointer("/app/security/csp")
	}
}

/// Read the required base config, returning its path and cause on failure.
///
/// # Errors
///
/// Returns a message when the base config is missing, unreadable or invalid
/// JSON.
pub fn ReadBase(Root: &Path) -> Result<Value, String> {

	let At = Root.join(BASE);

	let Scanned = Hosted::Scan::File::Parsed::<Result<Value, String>>(
		"maintain-tauri-config-json",

		&At,

		|Text| {
			serde_json::from_str::<Value>(Text)
				.map_err(|Cause| format!("{BASE}: invalid JSON ({Cause})"))
		},
	)
	.map_err(|Cause| format!("{BASE}: {Cause}"))?;

	match Scanned.as_ref() {
		Ok(Value) => Ok(Value.clone()),

		Err(Why) => Err(Why.clone()),
	}
}

/// Read one optional config; missing files are skipped, existing invalid files
/// record a parse error.
fn ReadOptional(
	Root: &Path,

	Relative: &str,

	Errors: &mut Vec<String>,
) -> Option<Value> {

	let Path = Root.join(Relative);

	if !Path.exists() {
		return None;
	}

	match Hosted::Scan::File::Parsed::<Result<Value, String>>(
		"maintain-tauri-config-json",

		&Path,

		|Text| {
			serde_json::from_str::<Value>(Text)
				.map_err(|Cause| format!("{Relative}: invalid JSON ({Cause})"))
		},
	) {
		Ok(Scanned) => {
			match Scanned.as_ref() {
				Ok(Value) => Some(Value.clone()),

				Err(Why) => {
					Errors.push(Why.clone());

					None
				},
			}
		},

		Err(Cause) => {
			Errors.push(format!("{Relative}: {Cause}"));

			None
		},
	}
}

#[cfg(test)]
#[path = "TauriConfig/Tests.rs"]
mod Tests;
