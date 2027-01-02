//! # Gate::Check::State::Checks::Store_Digest: Require the store digest of a string to equal the backplane digest.
//!
//! ## Contract
//!
//! - `Fn`: Require the store digest of a string to equal the backplane digest.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::State`; the parent module owns the shared
//!   contract.

/// Require the store digest of a string to equal the backplane digest.
pub fn Fn() -> Result<(), String> {
	match Projective::File::Digest_Of::Fn("gate")
		== Compositional::Graph::Fold::Digest_Of::Fn("gate")
	{
		true => Ok(()),

		false => {
			Err(String::from("store digest differs from backplane digest"))
		},
	}
}
