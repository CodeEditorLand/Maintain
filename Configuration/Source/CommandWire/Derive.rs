//! # CommandWire::Derive: the shared-derivation domain adapter
//!
//! ## Contract
//!
//! - `Domain` implements `Hosted::Derivation::Domain` with `ID =
//!   "Maintain.CommandWire"` and `VERSION = "command-wire/1"`.
//! - `Input { Root }` is the Land root; `Fingerprint` folds the domain id,
//!   version, generator and every direct input of `Facts::Inputs` (the channel
//!   table, priority table, Store vocabulary module tree, both descriptor row
//!   tables and both typed command enum declarations). Absolute roots never
//!   enter the key.
//! - `Derive` is pure and read-only: `Compute::Fn` joins the derived descriptor
//!   rows with the typed command variants and records every problem as an
//!   `Error` finding.
//! - `Artifacts` projects the generated Rust module and its certificate;
//!   `Provenance` stamps the same fields as the committed certificate;
//!   `Encode`/`Decode` persist the typed output for the machine's cache.
//!
//! ## Limits
//!
//! - No nested `Context::Derive`: `Compute::Fn` calls the existing
//!   `ReactorDescriptors::Derive_All::Fn` pure function directly, so the
//!   certificate key is the domain's own base key (no folded predecessor).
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

use super::{Compute, Facts, Model::Output, Render};

/// Input of the command-wire domain.
#[derive(Clone, Debug, Default)]
pub struct Input {
	pub Root: PathBuf,
}

impl Input {
	pub fn New(Root: impl Into<PathBuf>) -> Self { Input { Root: Root.into() } }
}

/// The command-wire derivation domain.
pub struct Domain;

impl DerivationDomain for Domain {
	type Input = Input;

	type Output = Output;

	const ID: &'static str = Render::Domain_ID;

	const VERSION: &'static str = Render::Domain_Version;

	fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error> {
		let mut Fp = Fingerprint::New();

		Fp.Text(Self::ID);

		Fp.Text(Self::VERSION);

		Fp.Text(Render::Generator);

		for &Relative in Facts::Inputs {
			Fp.Text(Relative);

			let Full = Input.Root.join(Relative);

			if Full.is_dir() {
				let (SHA256, Bytes) = Hosted::Digest::Tree::Directory(&Full)
					.map_err(|Why| {
						Error::Input(Self::ID, format!("{Relative}: {Why}"))
					})?;

				Fp.Text(&SHA256);

				Fp.U64(Bytes);
			} else {
				Fp.Path(&Full)?;
			}
		}

		Ok(Fp)
	}

	fn Derive(
		Input: &Self::Input,

		Context: &Context<'_>,
	) -> Result<Self::Output, Error> {
		let Output =
			Compute::Fn(&Input.Root).map_err(|Why| Error::Fn(Self::ID, Why))?;

		for Problem in &Output.Problems {
			Context.Finding(
				Severity::Error,
				"command-wire",
				Problem.clone(),
				None,
			);
		}

		Ok(Output)
	}

	fn Provenance(
		Input: &Self::Input,

		Output: &Self::Output,

		Certificate: &mut Hosted::Derivation::Certificate,
	) {
		Render::Stamp_Provenance(Input, Output, Certificate);
	}

	fn Encode(Output: &Self::Output) -> Option<Vec<u8>> {
		serde_json::to_vec(Output).ok()
	}

	fn Decode(Bytes: &[u8]) -> Option<Self::Output> {
		serde_json::from_slice(Bytes).ok()
	}

	fn Artifacts(Input: &Self::Input, Output: &Self::Output) -> Vec<Artifact> {
		Render::Artifacts(Input, Output)
	}
}

/// Derive the command-wire tables through the shared catalog machine without
/// writing artifacts.
///
/// # Errors
///
/// Returns the machine error for a refused input or derivation.
pub fn Derive(
	Root: &Path,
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
pub fn Emit(
	Root: &Path,
) -> Result<Hosted::Derivation::Emission<Output>, Error> {
	crate::Derivation::Catalog::Shared_Machine()
		.Emit::<Domain>(&Input::New(Root))
}
