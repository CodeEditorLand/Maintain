//! # Derivation::Catalog::Test::Opaque: zero-artifact fixture with no verifiable output identity
//!
//! ## Contract
//!
//! - `Domain` + `Hosted::Derivation::Domain`: returns `1` with no Encode/Decode or artifacts so the stage cache must stay `Uncached`/`Always_Run`.
//!
//! ## Limits
//!
//! - Test-only fixture.

pub(super) struct Domain;

impl Derivation_Domain for Domain {
	type Input = String;

	type Output = usize;

	const ID: &'static str = "Maintain.Test.OpaqueZeroArtifact";

	const VERSION: &'static str = "1";

	fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error> {
		let mut Fp = Fingerprint::New();

		Fp.Text(Self::ID);

		Fp.Text(Self::VERSION);

		Fp.Text(Input);

		Ok(Fp)
	}

	fn Derive(
		_Input: &Self::Input,

		_Context: &Context<'_>,
	) -> Result<Self::Output, Error> {
		Ok(1)
	}
}

use Hosted::Derivation::{Context, Domain as Derivation_Domain, Error, Fingerprint};
