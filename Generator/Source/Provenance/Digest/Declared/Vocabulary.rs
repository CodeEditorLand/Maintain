//! # Provenance::Digest::Declared::Vocabulary: Maintain ledger vocabulary adapter for declared rows
//!
//! ## Contract
//!
//! - `Vocabulary` implements `Hosted::Certificate::Declared::Vocabulary` with
//!   the Maintain ledger policy: declared path cleaning through
//!   `Declared::Clean::Fn`, pathish classification through `Declared::Pathish::Fn`
//!   and output commit policy through `Contract::Is_Build_Only` (`BuildOnly`
//!   under `Target/`, nested `/Target/` or the build-only generated prefixes;
//!   `CheckedIn` otherwise).
//!
//! ## Limits
//!
//! - Policy adapter only; row construction, classification and output state
//!   checking stay with `Hosted::Certificate::Declared`/`Output_State`.

/// The Maintain ledger vocabulary adapter.
pub struct Vocabulary;

impl Hosted::Certificate::Declared::Vocabulary for Vocabulary {
	fn Clean(&self, Declared: &str) -> String {
		crate::Provenance::Digest::Declared::Clean::Fn(Declared).to_string()
	}

	fn Pathish(&self, Text: &str) -> bool {
		crate::Provenance::Digest::Declared::Pathish::Fn(Text)
	}

	fn Is_Build_Only(&self, Path: &str) -> bool {
		crate::Provenance::Contract::Is_Build_Only(Path)
	}
}
