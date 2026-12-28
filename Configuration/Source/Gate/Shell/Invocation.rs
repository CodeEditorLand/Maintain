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

		let Text = M!((std::fs::read_to_string(&Package)) |> Context(Package.display()))?;

		let Value:serde_json::Value =
			M!((serde_json::from_str(&Text)) |> Context(Package.display()))?;

		let Some(Scripts) = M!(Value |> Key("scripts") |> Objected) else {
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
