//! # Gate::Shell: explicit decisions for every repository shell script
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>) -> Vec<Outcome>`: returns one named `Outcome` for each
//!   shell decision:
//!   - `ShellAllowlist`: every `.sh` under `Element/` or `Substrate/` is named
//!     `Run.sh` or `prepublishOnly.sh`.
//!   - `ShellShebang`: every `.sh` starts with `#!/usr/bin/env bash`.
//!   - `ShellInvocation`: every `package.json` script that names a `.sh` file
//!     invokes it with `bash`.
//! - `MUST` walk the tree fresh on each call and never keep a hand list of
//!   scripts (mechanism: `Hosted::Walk::Files_Any_Skipping` and
//!   `Hosted::Walk::Entries`).
//! - `MUST` report every offending path/script in the outcome detail and never
//!   stop at the first violation (mechanism: collect then join).
//! - `MUST NOT` execute any shell script or package script (mechanism:
//!   read-only file reads only).
//!
//! ## Limits
//!
//! - Does not inspect shell scripts outside `Element/` and `Substrate/`.
//! - Does not validate script bodies beyond the shebang and package invocation
//!   decision.
//! - Skips `Target`, `node_modules`, `.git` and `Dependency` while walking.

use std::path::Path;

use crate::Gate::Outcome;

/// The only shell script filenames the tree allows.
const Allowed:&[&str] = &["Run.sh", "prepublishOnly.sh"];

/// The required shebang for every shell script.
const Shebang:&str = "#!/usr/bin/env bash";

/// Directory names the walk never descends into.
const Skip:&[&str] = &["Target", "node_modules", ".git", "Dependency"];

/// Collect every `.sh` under the owned trees.
fn Scripts(LandRoot:&Path) -> Vec<std::path::PathBuf> {

	let mut Out = Vec::new();

	for Root in ["Element", "Substrate"] {
		Out.extend(Hosted::Walk::Files_Any_Skipping(
			&LandRoot.join(Root),

			&["sh"],

			Skip,
		));
	}

	Out.sort();

	Out
}

/// Every `.sh` filename must be in the allowlist.
fn Allowlist(LandRoot:&Path) -> Result<(), String> {

	let mut Offending = Vec::new();

	for Script in Scripts(LandRoot) {
		let Name =
			Script.file_name().and_then(|Each| Each.to_str()).unwrap_or("");

		if !Allowed.contains(&Name) {
			Offending.push(Script.display().to_string());
		}
	}

	match Offending.is_empty() {
		true => Ok(()),

		false => {
			Err(format!(
				"only Run.sh and prepublishOnly.sh are allowed: {}",

				Offending.join(", ")
			))
		},
	}
}

/// Every `.sh` must start with the bash shebang.
fn Shebang_Check(LandRoot:&Path) -> Result<(), String> {

	let mut Offending = Vec::new();

	for Script in Scripts(LandRoot) {
		let Text = std::fs::read_to_string(&Script)
			.map_err(|Cause| format!("{}: {Cause}", Script.display()))?;

		let First = Text.lines().next().unwrap_or("");

		if First != Shebang {
			Offending.push(format!("{}: `{First}`", Script.display()));
		}
	}

	match Offending.is_empty() {
		true => Ok(()),

		false => {
			Err(format!(
				"every .sh must start with `{Shebang}`: {}",

				Offending.join(", ")
			))
		},
	}
}

/// Every package.json script naming a `.sh` must invoke it with `bash`.
fn Invocation(LandRoot:&Path) -> Result<(), String> {

	let mut Offending = Vec::new();

	for Entry in Hosted::Walk::Entries(&LandRoot.join("Element")) {
		if !Entry.is_dir() {
			continue;
		}

		let Package = Entry.join("package.json");

		if !Package.is_file() {
			continue;
		}

		let Text = std::fs::read_to_string(&Package)
			.map_err(|Cause| format!("{}: {Cause}", Package.display()))?;

		let Value:serde_json::Value = serde_json::from_str(&Text)
			.map_err(|Cause| format!("{}: {Cause}", Package.display()))?;

		let Some(Scripts) =
			Value.get("scripts").and_then(|Each| Each.as_object())

		else {
			continue;
		};

		for (Key, Value) in Scripts {
			let Some(Command) = Value.as_str() else {
				continue;
			};

			if !Command.contains(".sh") {
				continue;
			}

			if !Command.trim_start().starts_with("bash ") {
				Offending.push(format!(
					"{} scripts.{Key}: `{Command}`",

					Entry.display()
				));
			}
		}
	}

	match Offending.is_empty() {
		true => Ok(()),

		false => {
			Err(format!(
				"package.json .sh invocations must use bash: {}",

				Offending.join(", ")
			))
		},
	}
}

/// Run the shell decision gates for one Land root.
pub fn Fn(LandRoot:&Path) -> Vec<Outcome> {

	vec![
		Outcome::New("ShellAllowlist", Allowlist(LandRoot)),

		Outcome::New("ShellShebang", Shebang_Check(LandRoot)),

		Outcome::New("ShellInvocation", Invocation(LandRoot)),
	]
}
