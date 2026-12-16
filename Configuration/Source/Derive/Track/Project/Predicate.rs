//! # Derive::Track::Project::Predicate: the forms a domain can claim
//!
//! ## What this is
//!
//! The closed set of predicate forms this extractor reads: an exact method, a
//! prefix, a suffix, and an unclassified expression.
//!
//! ## Why it exists
//!
//! A prefix claim and an exact claim are not interchangeable - `Window.` claims
//! every method that starts with it - so the form has to survive extraction.
//! The `Other` variant is the refusal: a condition the extractor cannot name is
//! recorded, not approximated.
//!
//! ## What it refuses
//!
//! - A widened form: an unreadable condition never becomes a prefix.
//! - A hidden condition: the expression text is kept so a reader can see what
//!   was not understood.

use serde::{Deserialize, Serialize};

/// One form a domain's `Matches` accepts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Enum {
	/// One exact method name.
	Exact(String),

	/// Every method starting with this text.
	Prefix(String),

	/// Every method ending with this text.
	Suffix(String),

	/// A condition this vocabulary does not classify.
	Other(String),
}
