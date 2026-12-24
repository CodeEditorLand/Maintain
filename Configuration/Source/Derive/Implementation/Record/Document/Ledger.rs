//! # Derive::Implementation::Record::Document::Ledger: The whole implementation-state ledger.
//!
//! ## Contract
//!
//! - `Struct`: The whole implementation-state ledger.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Record::Document`; the parent module owns the shared contract.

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

use crate::Derive::Implementation::Record::State::StateRow::Struct as StateRow;

use crate::Derive::Implementation::Record::State::Transition::Struct as Transition;

use crate::Derive::Implementation::Record::Document::Source::Struct as Source;

use crate::Derive::Implementation::Record::Document::ModuleTree::Struct as ModuleTree;

use crate::Derive::Implementation::Record::State::Row::Struct as Row;

use crate::Derive::Implementation::Record::State::Flight::Struct as Flight;

use crate::Derive::Implementation::Record::State::Completed::Struct as Completed;

use crate::Derive::Implementation::Record::State::Candidate::Struct as Candidate;

use crate::Derive::Implementation::Record::State::Verification::Struct as Verification;

use crate::Derive::Implementation::Record::State::Counts::Struct as Counts;
