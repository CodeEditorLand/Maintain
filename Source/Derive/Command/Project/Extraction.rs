//! # Derive::Command::Project::Extraction: what one module stated
//!
//! ## What this is
//!
//! The registrations, the contributions, and the registrar calls this
//! vocabulary could not classify.
//!
//! ## Why it exists
//!
//! A bounded extractor is only honest if its limits are part of its result. The
//! unresolved list is that statement: a call the extractor did not understand
//! is carried with its registrar name rather than silently omitted.
//!
//! ## What it refuses
//!
//! - A silent omission: every unclassified call is listed.
//! - A total: the record does not claim the module's registrations are
//!   complete.

use serde::{Deserialize, Serialize};

use super::{Contribution, Registration};

/// One module's registration facts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The command registrations, in source order.
	pub Registration:Vec<Registration::Struct>,

	/// The menu contributions, in source order.
	pub Contribution:Vec<Contribution::Struct>,

	/// Registrar calls this vocabulary does not classify.
	pub Unresolved:Vec<String>,
}
