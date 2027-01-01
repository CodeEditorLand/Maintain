//! # DeriveTrack::Track::Project::Domain: one domain as the dispatcher sees it
//!
//! ## Contract
//!
//! - `ProjectDomain`: one domain's `Name`, its `Order` in the `Try!` sequence
//!   from zero, the `Predicate` forms its `Matches` states, and the `Operation`
//!   its `CreateEffect` implements.
//! - `MUST` keep `Order` as a list position, not a set, because precedence is
//!   the semantics (mechanism: `Order:u32` field).
//!
//! ## Limits
//!
//! - Does not merge implemented operations into the predicate's claims.
//! - Does not record the file the domain was read from.
//!
//! Because: the first domain whose predicate accepts a method wins, and a
//! later domain with the right handler is unreachable.

/// One domain in the dispatcher.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectDomain {
	/// The domain's module name.
	pub Name: String,

	/// Its position in the `Try!` sequence, from zero.
	pub Order: u32,

	/// The forms its `Matches` accepts.
	pub Predicate: Vec<Predicate::ProjectPredicateEnum>,

	/// The operations its `CreateEffect` implements.
	pub Operation: Vec<String>,
}

/// Validates one ProjectDomain row: Name is required.
pub fn Validate_ProjectDomain(Body: &ProjectDomain) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("DeriveTrackProjectDomain: Name is required"));
	}

	Ok(())
}

// Canonical DeriveTrackProjectDomain Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectDomainKind,
	"DeriveTrackProjectDomain",
	ProjectDomain,
	Columns = ["Name", "Order", "Predicate", "Operation"],
	Validate = Validate_ProjectDomain
);

/// Canonical Container row for one ProjectDomain.
pub type ProjectDomainContainer = Carrier::Row<ProjectDomainKind>;

impl ProjectDomain {
	/// Wraps this ProjectDomain row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectDomainContainer {
		ProjectDomainContainer::From_Body(
			format!("DeriveTrackProjectDomain:{}", self.Name),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};

use super::Predicate;
