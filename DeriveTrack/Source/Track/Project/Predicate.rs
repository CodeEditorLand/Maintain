//! # DeriveTrack::Track::Project::Predicate: the forms a domain can claim
//!
//! ## Contract
//!
//! - `ProjectPredicateEnum`: the closed set of predicate forms: `Exact`, `Prefix`, `Suffix` and
//!   `Other`.
//! - `MUST` keep the form distinct: a prefix claim and an exact claim are not
//!   interchangeable (mechanism: separate variants).
//! - `MUST` record an unclassified condition as `Other` with its expression
//!   text, never widen it into a prefix (mechanism:
//!   `Extract::Form::ExprForms::Fn`).
//!
//! ## Limits
//!
//! - Does not evaluate a predicate against a method name;
//!   `Extract::Compare::Accepts::Fn` does that.
//! - Does not classify a condition beyond exact, prefix, suffix or other.
//!
//! Because: `Window.` claims every method that starts with it, so the form
//! must survive extraction.

/// One form a domain's `Matches` accepts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectPredicateEnum {

	/// One exact method name.
	Exact(String),

	/// Every method starting with this text.
	Prefix(String),

	/// Every method ending with this text.
	Suffix(String),

	/// A condition this vocabulary does not classify.
	Other(String),
}

use serde::{Deserialize, Serialize};
