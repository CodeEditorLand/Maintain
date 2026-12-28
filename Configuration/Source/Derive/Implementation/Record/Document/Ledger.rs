//! # Derive::Implementation::Record::Document::Ledger: The whole implementation-state ledger.
//!
//! ## Contract
//!
//! - `Struct`: The whole implementation-state ledger.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Record::Document`; the parent module
//!   owns the shared contract.

/// The whole implementation-state ledger.
#[derive(Clone, Serialize)]
pub struct Struct {

	/// The ledger schema.
	pub Schema:String,

	/// The basis sentence.
	pub Basis:String,

	/// The working-tree revision marker.
	pub Revision:String,

	/// The state vocabulary.
	pub States:Vec<StateRow>,

	/// The transitions.
	pub Transitions:Vec<Transition>,

	/// The invariants.
	pub Invariants:Vec<String>,

	/// The sources read.
	pub Sources:Vec<Source>,

	/// The derived module trees.
	pub ModuleTrees:Vec<ModuleTree>,

	/// The derived counts.
	pub Counts:Counts,

	/// Every derived row.
	pub Rows:Vec<Row>,

	/// The missing row ids.
	pub Missing:Vec<String>,

	/// The active changes.
	pub InFlight:Vec<Flight>,

	/// The Maintain candidates.
	pub Candidates:Vec<Candidate>,

	/// The static verification record.
	pub Verification:Verification,

	/// The completed changes reflected by this refresh.
	pub Completed:Vec<Completed>,
}

use serde::{Deserialize, Serialize};

use crate::Derive::Implementation::Record::{
	Document::{ModuleTree::Struct as ModuleTree, Source::Struct as Source},
	State::{
		Candidate::Struct as Candidate,
		Completed::Struct as Completed,
		Counts::Struct as Counts,
		Flight::Struct as Flight,
		Row::Struct as Row,
		StateRow::Struct as StateRow,
		Transition::Struct as Transition,
		Verification::Struct as Verification,
	},
};
