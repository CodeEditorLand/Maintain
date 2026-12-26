//! # Gate::Shell::Invocation: Every package.json script naming a `.sh` must invoke it with `sh`.
//!
//! ## Contract
//!
//! - `Fn`: Every package.json script naming a `.sh` must invoke it with `sh`.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Shell`; the parent module owns the shared contract.

/// Every package.json script naming a `.sh` must invoke it with `sh`.
pub fn Fn(LandRoot:&Path) -> Result<(), String> {

	let mut Offending = Vec::new();

	for Entry in Hosted::Walk::Entries::Fn(&LandRoot.join("Element")) {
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

			if !Command.trim_start().starts_with("sh ") {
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
				"package.json .sh invocations must use sh: {}",

				Offending.join(", ")
			))
		},
	}
}

use std::path::Path;
