//! # Derivation::Catalog::Test::Drift: zero-artifact fixture whose output follows a file
//!
//! ## Contract
//!
//! - `Domain`/`Input`/`Output` + `Hosted::Derivation::Domain`: reads the input file, trims its text and emits no artifacts so output drift at the same key is observable.
//!
//! ## Limits
//!
//! - Test-only fixture.

pub(super) struct Domain;

#[derive(Clone)]
pub(super) struct Input {
	pub(super) File: PathBuf,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Output {
	pub(super) Value: String,
}

impl Derivation_Domain for Domain {
	type Input = Input;

	type Output = Output;

	const ID: &'static str = "Maintain.Test.DriftZeroArtifact";

	const VERSION: &'static str = "1";

	fn Fingerprint(_Input: &Self::Input) -> Result<Fingerprint, Error> {
		let mut Fp = Fingerprint::New();

		Fp.Text(Self::ID);

		Fp.Text(Self::VERSION);

		Ok(Fp)
	}

	fn Derive(
		Input: &Self::Input,

		_Context: &Context<'_>,
	) -> Result<Self::Output, Error> {
		let Value = Hosted::Scan::File::Text(&Input.File)
			.map_err(|Why| Error::Fn(Self::ID, Why.to_string()))?;

		Ok(Output { Value: Value.trim().to_string() })
	}

	fn Encode(Output: &Self::Output) -> Option<Vec<u8>> {
		Some(Output.Value.as_bytes().to_vec())
	}

	fn Decode(Bytes: &[u8]) -> Option<Self::Output> {
		String::from_utf8(Bytes.to_vec())
			.ok()
			.map(|Value| Output { Value })
	}
}

use std::path::PathBuf;

use Hosted::Derivation::{Context, Domain as Derivation_Domain, Error, Fingerprint};
