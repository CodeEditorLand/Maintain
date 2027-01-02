//! # Configuration::Load: read `land-config.json`
//!
//! ## Contract
//!
//! - `Config_File: &str`: the one workspace-relative configuration path
//!   (`.vscode/land-config.json`); all production path joins use this const.
//! - `Fn(ConfigPath) -> Result<Configuration::MaintainConfigurationRow,
//!   String>`: reads the file at `ConfigPath` and parses it as JSON5.
//! - `Workspace::Fn(WorkspaceRoot) ->
//!   Result<Configuration::MaintainConfigurationRow, String>`: joins
//!   `Config_File` onto `WorkspaceRoot` and delegates to `Fn`.
//! - `MUST` accept comments in the file (mechanism: `json5::from_str`).
//! - Refuses a missing file, a read failure and a parse failure with
//!   `Err(String)` (mechanism: `Result` and the `M` context macro).
//!
//! ## Limits
//!
//! - Does not supply defaults for absent keys: a missing file is an error, not
//!   an empty configuration.
//! - Does not search for the file: the caller names the path or the root.
//!
//! Cohesive mechanism: `Workspace::Fn` joins the one relative path and
//! delegates to `Fn`; both are the one reader.
//! Test harness: the inline `Tests` module holds the discovery identity
//! `test_load_config` and is not renamed.

/// The one workspace-relative configuration path.
pub const Config_File: &str = ".vscode/land-config.json";

pub mod Workspace {
	//! # Configuration::Load::Workspace: load from a workspace root
	//!
	//! ## Contract
	//!
	//! - `Fn(WorkspaceRoot) -> Result<Configuration::MaintainConfigurationRow,
	//!   String>`: joins `.vscode/land-config.json` onto `WorkspaceRoot` and
	//!   delegates to the parent `Fn`.
	//!
	//! ## Limits
	//!
	//! - Does not search upward for a workspace root: the root is named.
	//! - Does not supply a default: a missing file is an error.

	/// Load the configuration file below `WorkspaceRoot`.
	///
	/// # Errors
	///
	/// Returns `Err` when the joined file is missing, unreadable or not valid
	/// JSON5, as reported by `Fn`.
	pub fn Fn(
		WorkspaceRoot: &str,
	) -> Result<crate::Configuration::MaintainConfigurationRow, String> {
		let ConfigPath =
			std::path::Path::new(WorkspaceRoot).join(crate::Configuration::Load::Config_File);

		crate::Configuration::Load::Fn(&ConfigPath)
	}
}

/// Load the configuration file at `ConfigPath`.
///
/// # Errors
///
/// Returns `Err` when `ConfigPath` does not exist, cannot be read, or its
/// contents are not valid JSON5.
pub fn Fn(
	ConfigPath: &Path,
) -> Result<crate::Configuration::MaintainConfigurationRow, String> {
	match ConfigPath.exists() {
		true => {},

		false => {
			return Err(format!(
				"Configuration file not found: {}",
				ConfigPath.display()
			));
		},
	}

	let Content = M!(Hosted::Scan::File::Text(ConfigPath) |> Context("Failed to read config file"))?;

	Ok({
		let Eliminated: crate::Configuration::MaintainConfigurationRow = M!(json5::from_str(&Content) |> Context("Failed to parse config JSON"))?;

		Eliminated
	})
}

/// The loader reads JSON5 with comments and refuses a missing or malformed
/// file; `Workspace::Fn` resolves the `.vscode` path from a workspace root.
#[cfg(test)]
mod Tests {
	/// Write one fixture file below a process-scoped temporary directory.
	fn Fixture(Name: &str, Text: &str) -> std::path::PathBuf {
		let Dir = std::env::temp_dir()
			.join(format!("land-config-load-{Name}-{}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Dir);

		std::fs::create_dir_all(&Dir).expect("create fixture directory");

		let Path = Dir.join("land-config.json");

		std::fs::write(&Path, Text).expect("write fixture config");

		Path
	}

	/// A valid JSON5 file with a comment loads into the typed root.
	#[test]
	fn test_load_config() {
		let Path = Fixture(
			"valid",
			"// Land configuration\n{ \"version\": \"1\", \"profiles\": {}, }\n",
		);

		let Loaded = Fn(&Path).expect("loads valid JSON5 with comments");

		assert_eq!(Loaded.Version, "1");

		assert!(Loaded.Profiles.is_empty());

		let _ = std::fs::remove_dir_all(Path.parent().expect("parent"));
	}

	/// A missing file is refused by name.
	#[test]
	fn test_load_config_refuses_missing_file() {
		let Path = std::env::temp_dir()
			.join(format!("land-config-missing-{}.json", std::process::id()));

		let _ = std::fs::remove_file(&Path);

		let Error = Fn(&Path).expect_err("a missing file is refused");

		assert!(Error.contains("not found"), "{Error}");
	}

	/// Malformed JSON5 is refused with the parse context.
	#[test]
	fn test_load_config_refuses_malformed_json5() {
		let Path = Fixture("malformed", "{ \"version\": ");

		let Error = Fn(&Path).expect_err("malformed JSON5 is refused");

		assert!(Error.contains("Failed to parse config"), "{Error}");

		let _ = std::fs::remove_dir_all(Path.parent().expect("parent"));
	}

	/// `Workspace::Fn` reads `.vscode/land-config.json` below the root.
	#[test]
	fn test_load_config_workspace() {
		let Dir = std::env::temp_dir()
			.join(format!("land-config-workspace-{}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Dir);

		let Config_Path = Dir.join(crate::Configuration::Load::Config_File);

		std::fs::create_dir_all(Config_Path.parent().expect("parent"))
			.expect("create .vscode");

		std::fs::write(
			&Config_Path,
			"{ \"version\": \"2\", \"profiles\": {} }\n",
		)
		.expect("write workspace config");

		assert_eq!(
			Workspace::Fn(Dir.to_str().expect("utf-8 fixture path"))
				.expect("loads workspace config")
				.Version,
			"2"
		);

		let _ = std::fs::remove_dir_all(&Dir);
	}

	use super::*;
}

use std::path::Path;
