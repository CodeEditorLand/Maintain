//! # Update::Planning::Plan::Model::Refusal: one entry the pass saw and did not touch
//!
//! ## Contract
//!
//! - `ModelRefusal`: one entry the pass saw and did not touch: `File`, `Name`
//!   and `Reason`.
//! - `MUST` carry a non-empty reason naming the rule that refused the entry
//!   (mechanism: `Reason: String`).
//! - `MUST` use `*` in `Name` when the whole file is refused (mechanism:
//!   `Refuse::Fn`).
//!
//! ## Limits
//!
//! - Reports a refusal only; it never repairs or acts on it.
//! - Does not judge the policy; `Reason` states the rule and what would allow
//!   it.

/// One entry the pass saw and did not touch, with the reason.
#[derive(Debug, Clone)]
pub struct ModelRefusal {
	/// The manifest the entry sits in.
	pub File: PathBuf,

	/// The dependency name, or `*` when the whole file is refused.
	pub Name: String,

	/// Which rule refused the entry, and what it would need to allow it.
	pub Reason: String,
}

use std::path::PathBuf;
