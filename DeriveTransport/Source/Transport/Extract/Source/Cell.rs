//! # DeriveTransport::Transport::Extract::Source::Cell: The value of one named string cell, or an empty string.
//!
//! ## Contract
//!
//! - `Fn`: the value of one named string cell, or an empty string.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTransport::Transport::Extract::Source`; the parent
//!   module owns the shared contract.

/// The value of one named string cell, or an empty string.
pub fn Fn(Row: &BBTreeMap<String, String>, Name: &str) -> String {
	Row.get(Name).cloned().unwrap_or_default()
}

use bbtree::unsync::BBTreeMap;
