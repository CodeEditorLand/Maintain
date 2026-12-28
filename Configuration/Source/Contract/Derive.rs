//! # Contract::Derive: derive and validate the cross-language contract schema
//!
//! ## Contract
//!
//! - `Fn(Root) -> Result<Output, String>` reads the authored typed schema
//!   (`Facts::Types`), validates its structure, runs every drift pin against
//!   the authoritative upstream/Rust/Mountain sources and returns the typed
//!   output with one `pass`/`error` row per check and every error message in
//!   `Problems`.
//! - `Domain` implements `Hosted::Derivation::Domain` with `ID =
//!   "Maintain.Contract.CrossLanguage"` and `VERSION = "cross-language/1"`.
//!   `Fingerprint` folds the domain id, version, generator, the canonical
//!   schema digest and every pinned source file (raw bytes).
//! - `Derive` is pure and read-only; every problem is reported as an `Error`
//!   finding. `Artifacts` projects the generated TS module, the generated Rust
//!   module and the checked-in certificate; `Provenance` stamps the same fields
//!   as the certificate; `Encode`/`Decode` persist the typed output for the
//!   machine cache.
//!
//! ## Limits
//!
//! - No nested `Context::Derive`: pinned upstream/Rust/Mountain sources are
//!   direct inputs of this domain, not predecessor derivations.
//! - `Machine::Emit::<Domain>` is the only write path; `Derive` never writes.

use std::path::{Path, PathBuf};

use Hosted::Derivation::{
	Artifact,
	Context,
	Domain as DerivationDomain,
	Error,
	Fingerprint,
	Severity,
};

use super::{
	Facts,
	Model::{Output, Output_Schema},
	Render,
};

/// Input of the cross-language contract domain.
#[derive(Clone, Debug, Default)]
pub struct Input {
	pub Root:PathBuf,
}

impl Input {
	pub fn New(Root:impl Into<PathBuf>) -> Self { Input { Root:Root.into() } }
}

fn Contract_Count(Types:&[super::Model::Type_Def]) -> usize {
	let mut Names:Vec<&str> = Vec::new();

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
pub fn Fn(Root:&Path) -> Result<Output, String> {
	let Types = Facts::Types();

	let Source_Digest = Facts::Schema_Digest(&Types);

	let mut Checks:Vec<crate::Tools::Derive::CheckRow> = Vec::new();

	let mut Problems:Vec<String> = Vec::new();

	let Schema_Problems = Facts::Validate_Schema(&Types);

	if Schema_Problems.is_empty() {
		Checks.push(crate::Tools::Derive::CheckRow {
			Check:String::from("Schema"),

			Detail:format!(
				"types={} contracts={}",
				Types.len(),
				Contract_Count(&Types)
			),

			Level:String::from("pass"),
		});
	} else {
		Checks.push(crate::Tools::Derive::CheckRow {
			Check:String::from("Schema"),

			Detail:Schema_Problems.join("; "),

			Level:String::from("error"),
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
		Schema:String::from(Output_Schema),

		Source_Digest,

		Types,

		TypeScript_Path:String::from(Render::TypeScript_Path),

		Rust_Path:String::from(Render::Rust_Path),

		Checks,

		Problems,
	})
}

/// The cross-language contract derivation domain.
pub struct Domain;

impl DerivationDomain for Domain {
	type Input = Input;

	type Output = Output;

	const ID:&'static str = Render::Domain_ID;

	const VERSION:&'static str = Render::Domain_Version;

	fn Fingerprint(Input:&Self::Input) -> Result<Fingerprint, Error> {
		let Types = Facts::Types();

		let Digest = Facts::Schema_Digest(&Types);

		let mut Fp = Fingerprint::New();

		Fp.Text(Self::ID);

		Fp.Text(Self::VERSION);

		Fp.Text(Render::Generator);

		Fp.Text(&Digest);

		for &Relative in Facts::Inputs {
			Fp.Text(Relative);

			Fp.Path(&Input.Root.join(Relative))?;
		}

		Ok(Fp)
	}

	fn Derive(
		Input:&Self::Input,

		Context:&Context<'_>,
	) -> Result<Self::Output, Error> {
		let Output = Fn(&Input.Root).map_err(|Why| Error::Fn(Self::ID, Why))?;

		for Problem in &Output.Problems {
			Context.Finding(Severity::Error, "contract", Problem.clone(), None);
		}

		Ok(Output)
	}

	fn Provenance(
		Input:&Self::Input,

		Output:&Self::Output,

		Certificate:&mut Hosted::Derivation::Certificate,
	) {
		Render::Stamp_Provenance(Input, Output, Certificate);
	}

	fn Encode(Output:&Self::Output) -> Option<Vec<u8>> {
		serde_json::to_vec(Output).ok()
	}

	fn Decode(Bytes:&[u8]) -> Option<Self::Output> {
		serde_json::from_slice(Bytes).ok()
	}

	fn Artifacts(Input:&Self::Input, Output:&Self::Output) -> Vec<Artifact> {
		Render::Artifacts(Input, Output)
	}
}

/// Derive the cross-language contract schema through the shared catalog machine
/// without writing artifacts.
///
/// # Errors
///
/// Returns the machine error for a refused input or derivation.
pub fn Derive(
	Root:&Path,
) -> Result<Hosted::Derivation::Outcome<Output>, Error> {
	crate::Derivation::Catalog::Shared_Machine()
		.Derive::<Domain>(&Input::New(Root))
}

/// Derive and write changed artifacts write-if-changed through the shared
/// catalog machine.
///
/// # Errors
///
/// Returns the machine error for a refused input, derivation or write.
pub fn Emit(Root:&Path) -> Result<Hosted::Derivation::Emission<Output>, Error> {
	crate::Derivation::Catalog::Shared_Machine()
		.Emit::<Domain>(&Input::New(Root))
}
