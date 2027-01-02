//! # Derivation::Catalog::Test::Zero: zero-artifact fixture domain
//!
//! ## Contract
//!
//! - `Domain`/`Input`/`Output` + `Hosted::Derivation::Domain`: uppercases the input source, encodes/decodes its output value and emits no artifacts.
//!
//! ## Limits
//!
//! - Test-only fixture.

pub(super) struct Domain;

#[derive(Clone)]
pub(super) struct Input {
	pub(super) Source: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Output {
	pub(super) Value: String,
}

impl Derivation_Domain for Domain {
	type Input = Input;

	type Output = Output;

	const ID: &'static str = "Maintain.Test.ZeroArtifact";

	const VERSION: &'static str = "1";

	fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error> {
		let mut Fp = Fingerprint::New();

		Fp.Text(Self::ID);

		Fp.Text(Self::VERSION);

		Fp.Text(&Input.Source);

		Ok(Fp)
	}

	fn Derive(
		Input: &Self::Input,

		_Context: &Context<'_>,
	) -> Result<Self::Output, Error> {
		Ok(Output { Value: Input.Source.to_uppercase() })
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

use Hosted::Derivation::{Context, Domain as Derivation_Domain, Error, Fingerprint};
