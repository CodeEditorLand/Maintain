//! # Contract::Derive: validate the cross-language contract schema
//!
//! ## Contract
//!
//! - `Fn(Root) -> Result<Output, String>` reads the authored typed schema
//!   (`Facts::Types`), validates its structure, runs every drift pin against
//!   the authoritative upstream/Rust/Mountain sources and returns the typed
//!   output with one `pass`/`error` row per check and every error message in
//!   `Problems`.
//! - The separate `Maintain.Contract.CrossLanguage` domain is retired: this
//!   function is called by the one `Maintain.Codegen.DTO` domain
//!   (`Derivation::DTO`), which owns the fingerprint (schema digest + every
//!   pinned source + `Contract/**` sources), the rendered TS/Rust artifacts,
//!   the DTO certificate and the typed `CrossLanguage` redb rows.
//!
//! ## Limits
//!
//! - Read-only: never writes artifacts; `Maintain Codegen DTO` is the only
//!   write path.

use std::path::Path;

use super::{
	Facts,
	Model::{Output, Output_Schema},
	Render,
};

fn Contract_Count(Types: &[super::Model::Type_Def]) -> usize {
	let mut Names: Vec<&str> = Vec::new();

	for Type in Types {
		if !Names.contains(&Type.Contract.as_str()) {
			Names.push(Type.Contract.as_str());
		}
	}

	Names.len()
}

/// Derive and validate the authored schema at `Root`.
///
/// # Errors
///
/// Returns a refusal when the authored schema is structurally invalid.
pub fn Fn(Root: &Path) -> Result<Output, String> {
	let Types = Facts::Types();

	let Source_Digest = Facts::Schema_Digest(&Types);

	let mut Checks: Vec<::Generator::Validate::CheckRow> = Vec::new();

	let mut Problems: Vec<String> = Vec::new();

	let Schema_Problems = Facts::Validate_Schema(&Types);

	if Schema_Problems.is_empty() {
		Checks.push(::Generator::Validate::CheckRow {
			Check: String::from("Schema"),

			Detail: format!(
				"types={} contracts={}",
				Types.len(),
				Contract_Count(&Types)
			),

			Level: String::from("pass"),
		});
	} else {
		Checks.push(::Generator::Validate::CheckRow {
			Check: String::from("Schema"),

			Detail: Schema_Problems.join("; "),

			Level: String::from("error"),
		});

		Problems.extend(Schema_Problems);
	}

	for Row in Facts::Check_Pins(Root, &Types) {
		if Row.Level == "error" {
			Problems.push(format!("{}: {}", Row.Check, Row.Detail));
		}

		Checks.push(Row);
	}

	Ok(Output {
		Schema: String::from(Output_Schema),

		Source_Digest,

		Types,

		TypeScript_Path: String::from(Render::TypeScript_Path::Const),

		Rust_Path: String::from(Render::Rust_Path::Const),

		Checks,

		Problems,
	})
}
