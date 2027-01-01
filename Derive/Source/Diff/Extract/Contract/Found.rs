//! # Derive::Diff::Extract::Contract::Found: What one pass produced.
//!
//! ## Contract
//!
//! - `ContractFound`: What one pass produced.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Diff::Extract::Contract`; the parent module owns the
//!   shared contract.

/// What one pass produced.
#[derive(Clone)]
pub struct ContractFound {
	/// The realizations it understood.
	pub Records: Vec<Realization::ProjectRealization>,

	/// Every plain object-property member of the factory object, readable or
	/// not.
	pub Candidate: u32,
}

// Canonical DeriveContractFound Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ContractFoundKind,
	"DeriveContractFound",
	ContractFound,
	Columns = ["Records", "Candidate"]
);

/// Canonical Container row for one ContractFound.
pub type ContractFoundContainer = Carrier::Row<ContractFoundKind>;

impl ContractFound {
	/// Wraps this ContractFound row as one canonical Container row.
	pub fn As_Container(&self) -> ContractFoundContainer {
		ContractFoundContainer::From_Body(
			format!("DeriveContractFound:{}", self.Candidate),
			self.clone(),
		)
	}
}

use crate::Diff::Project::Realization;
