//! # DeriveHandler::Handler::Extract::Read::Normalise: the alphanumeric lower-case spelling of a name, so acronym runs, camel case and underscores normalise to the same key
//!
//! ## Contract
//!
//! - `Fn`: the alphanumeric lower-case spelling of a name, so acronym runs,
//!   camel case and underscores normalise to the same key.
//!
//! ## Limits
//!
//! - One leaf of `DeriveHandler::Handler::Extract::Read`; the parent module
//!   owns the shared contract.

/// The alphanumeric lower-case spelling of a name, so acronym runs, camel
/// case and underscores normalise to the same key.
pub fn Fn(Name: &str) -> String {
	Name.chars()
		.filter(|C: &char| C.is_alphanumeric())
		.flat_map(char::to_lowercase)
		.collect()
}
