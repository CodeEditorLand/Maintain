//! # Gate::Generation::At::TypeScript_Validity_Check_At: Validate every generated `.ts` output in the generation ledger through the
//!
//! ## Contract
//!
//! - `Fn`: Validate every generated `.ts` output in the generation ledger
//!   through the
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::At`; the parent module owns the shared
//!   contract.

/// Validate every generated `.ts` output in the generation ledger through the
/// shared tsrs gate at its real path, including `.ts`/`.d.ts` files below a
/// directory output.
///
/// # Errors
///
/// Returns the first tsrs refusal, naming the generated output, or an error
/// when the ledger names no TypeScript output at all.
pub fn Fn(LandRoot:&Path) -> Result<(), String> {
	Check(LandRoot, &crate::Registry::Ledger::Fn())
}

/// Validate every generated `.ts` output of an explicit ledger view through
/// the shared tsrs gate at its real path.
pub fn Check(
	LandRoot:&Path,

	Ledger:&crate::Registry::Ledger::Struct,
) -> Result<(), String> {
	let mut Checked = 0usize;

	for Row in &Ledger.Generators {
		if Row.Status == "Retired" {
			continue;
		}

		for Output in &Row.Outputs {
			let (Path, Section) = match Output.split_once('#') {
				Some((Path, Section)) => (Path, Some(Section)),

				None => (Output.as_str(), None),
			};

			if Section.is_some() {
				continue;
			}

			if Path.starts_with("Target/")
				|| Path.contains("/Target/")
				|| Path.contains('*')
			{
				continue;
			}

			let At = LandRoot.join(Path);

			if At.is_dir() {
				for File in Hosted::Walk::Files::Fn(&At, Some("ts")) {
					let Relative = File.strip_prefix(LandRoot).unwrap_or(&File);

					let Ok(Text) = std::fs::read_to_string(&File) else {
						continue;
					};

					::Generator::TypeCheck::Gate(
						&format!("Gate {}", Relative.display()),
						&Text,
						&File,
					)?;

					Checked += 1;
				}

				continue;
			}

			if !Path.ends_with(".ts") {
				continue;
			}

			let Ok(Text) = std::fs::read_to_string(&At) else {
				continue;
			};

			::Generator::TypeCheck::Gate(&format!("Gate {Path}"), &Text, &At)?;

			Checked += 1;
		}
	}

	if Checked == 0 {
		return Err(String::from(
			"the generation ledger names no generated TypeScript output or \
			 directory `.ts` file",
		));
	}

	Ok(())
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};
