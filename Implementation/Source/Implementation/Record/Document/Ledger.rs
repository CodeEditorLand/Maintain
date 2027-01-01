//! # Implementation::Record::Document::Ledger: The whole implementation-state ledger.
//!
//! ## Contract
//!
//! - `DocumentLedger`: The whole implementation-state ledger.
//!
//! ## Limits
//!
//! - One leaf of `Implementation::Record::Document`; the parent module owns the
//!   shared contract.

/// The whole implementation-state ledger.
#[derive(Clone, Serialize)]
pub struct DocumentLedger {
	/// The ledger schema.
	pub Schema: String,

	/// The basis sentence.
	pub Basis: String,

	/// The working-tree revision marker.
	pub Revision: String,

	/// The state vocabulary.
	pub States: Vec<StateRow>,

	/// The transitions.
	pub Transitions: Vec<Transition>,

	/// The invariants.
	pub Invariants: Vec<String>,

	/// The sources read.
	pub Sources: Vec<Source>,

	/// The derived module trees.
	pub ModuleTrees: Vec<ModuleTree>,

	/// The derived counts.
	pub Counts: Counts,

	/// Every derived row.
	pub Rows: Vec<Row>,

	/// The missing row ids.
	pub Missing: Vec<String>,

	/// The active changes.
	pub InFlight: Vec<Flight>,

	/// The Maintain candidates.
	pub Candidates: Vec<Candidate>,

	/// The static verification record.
	pub Verification: Verification,

	/// The completed changes reflected by this refresh.
	pub Completed: Vec<Completed>,
}

/// Validates one DocumentLedger row: Schema is required.
pub fn Validate_DocumentLedger(Body: &DocumentLedger) -> Result<(), String> {
	if Body.Schema.trim().is_empty() {
		return Err(String::from(
			"ImplementationDocumentLedger: Schema is required",
		));
	}

	Ok(())
}

// Canonical ImplementationDocumentLedger Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	DocumentLedgerKind,
	"ImplementationDocumentLedger",
	DocumentLedger,
	Columns = [
		"Schema",
		"Basis",
		"Revision",
		"States",
		"Transitions",
		"Invariants",
		"Sources",
		"ModuleTrees",
		"Counts",
		"Rows",
		"Missing",
		"InFlight",
		"Candidates",
		"Verification",
		"Completed"
	],
	Validate = Validate_DocumentLedger
);

/// Canonical Container row for one DocumentLedger.
pub type DocumentLedgerContainer = Carrier::Row<DocumentLedgerKind>;

impl DocumentLedger {
	/// Wraps this DocumentLedger row as one canonical Container row.
	pub fn As_Container(&self) -> DocumentLedgerContainer {
		DocumentLedgerContainer::From_Body(
			format!("ImplementationDocumentLedger:{}", self.Schema),
			self.clone(),
		)
	}
}

use serde::Serialize;

use crate::Record::{
	Document::{
		ModuleTree::DocumentModuleTree as ModuleTree,
		Source::DocumentSourceRow as Source,
	},
	State::{
		Candidate::StateCandidate as Candidate,
		Completed::StateCompleted as Completed,
		Counts::StateCountsRow as Counts,
		Flight::StateFlight as Flight,
		Row::StateRowRow as Row,
		StateRow::StateStateRowRow as StateRow,
		Transition::StateTransition as Transition,
		Verification::StateVerification as Verification,
	},
};
