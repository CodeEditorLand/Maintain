//! # DeriveTransport::Transport::Project::Name::Normalise: The normalised spelling of one transport name.
//!
//! ## Contract
//!
//! - `Fn`: the normalised spelling of one transport name: a leading `$` dropped
//!   and the value lowercased.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTransport::Transport::Project::Name`; the parent module
//!   owns the shared contract.

/// The normalised spelling of one transport name: a leading `$` dropped and
/// the value lowercased.
pub fn Fn(Value: &str) -> String {
	Value.trim_start_matches('$').to_lowercase()
}
