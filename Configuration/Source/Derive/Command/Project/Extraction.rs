//! # Derive::Command::Project::Extraction: what one module stated
//!
//! ## Contract
//!
//! - `Struct`: one module's `Registration` and `Contribution` records in source
//!   order, plus the registrar calls in `Unresolved`.
//! - `MUST NOT` claim completeness: every unclassified call is listed in
//!   `Unresolved` (mechanism: `Extract`'s `match` over registrar calls).
//! - `MUST` keep each list in source order (mechanism: `Vec` push order).
//!
//! ## Limits
//!
//! - Does not claim the module's registrations are complete.
//! - Does not carry the source path or a span.

use serde::{Deserialize, Serialize};

use crate::Derive::Command::Project::Contribution;
use crate::Derive::Command::Project::Registration;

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
