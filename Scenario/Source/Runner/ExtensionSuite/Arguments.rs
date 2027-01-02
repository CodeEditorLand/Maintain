//! # Scenario::Runner::ExtensionSuite::Arguments: Resolves one suite row's `launch` contract into the packaged app argv: relative path flag values resolve against the staging root, a `temporary` workspace appends the fresh `--Folder`, and the run-scoped `--user-data-dir` isolates the profile.
//!
//! ## Contract
//!
//! - `Fn`: Resolves one suite row's `launch` contract into the packaged app
//!   argv: relative path flag values resolve against the staging root, a
//!   `temporary` workspace appends the fresh `--Folder`, and the run-scoped
//!   `--user-data-dir` isolates the profile.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::ExtensionSuite`; the parent module owns the
//!   shared contract.

/// Resolves one suite row's `launch` contract into the packaged app argv:
/// relative path flag values resolve against the staging root, a `temporary`
/// workspace appends the fresh `--Folder`, and the run-scoped
/// `--user-data-dir` isolates the profile.
pub fn Fn(
	Row: &Value,

	Target_Root: &Path,

	Workspace: Option<&Path>,

	User_Data_Dir: Option<&Path>,
) -> Result<Vec<String>, String> {
	let ID = Row.get("id").and_then(Value::as_str).unwrap_or("");

	let Some(Launch) = Row.get("launch") else {
		return Err(format!(
			"suite {ID} has no launch contract: restage the tree so the manifest carries launch rows"
		));
	};

	let Some(Values) = Launch.get("arguments").and_then(Value::as_array) else {
		return Err(format!("suite {ID} launch contract has no arguments"));
	};

	let mut Arguments: Vec<String> = Vec::new();

	for Value in Values {
		let Some(Text) = Value.as_str() else {
			return Err(format!(
				"suite {ID} launch argument is not a string: {Value}"
			));
		};

		Arguments.push(Text.to_string());
	}

	let Path_Flags = [
		"--extensionDevelopmentPath",
		"--ExtensionTestsPath",
		"--Folder",
		"--Workspace",
	];

	let mut Index = 0usize;

	while Index + 1 < Arguments.len() {
		if Path_Flags.contains(&Arguments[Index].as_str()) {
			let Value = Arguments[Index + 1].clone();

			if !Path::new(&Value).is_absolute() {
				Arguments[Index + 1] =
					Target_Root.join(&Value).display().to_string();
			}

			Index += 2;
		} else {
			Index += 1;
		}
	}

	if Launch.get("workspaceKind").and_then(Value::as_str) == Some("temporary")
	{
		let Some(Workspace) = Workspace else {
			return Err(format!(
				"suite {ID} opens a temporary workspace: the runner must supply one"
			));
		};

		Arguments.push(String::from("--Folder"));

		Arguments.push(Workspace.display().to_string());
	}

	if let Some(User_Data_Dir) = User_Data_Dir {
		Arguments.push(String::from("--user-data-dir"));

		Arguments.push(User_Data_Dir.display().to_string());
	}

	Ok(Arguments)
}

use std::path::Path;

use serde_json::Value;
