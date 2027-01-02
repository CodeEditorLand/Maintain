//! # Derive::Relay::Check::Validate: validate every table key against the generated `MainThreadProtocol` inventory and every value against the wire vocabulary
//!
//! ## Contract
//!
//! - `Fn`: validate every table key against the generated `MainThreadProtocol`
//!   inventory (`MainContext`) and every value against the wire vocabulary.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Check`; the parent module owns the shared
//!   contract.

/// Validate every table key against the generated `MainThreadProtocol`
/// inventory and every value against the wire vocabulary.
pub fn Fn(
	Table: &Table::RecordTable,

	Context: &MainContext::SourceMainContext,

	Vocabulary: &Vocabulary::CheckVocabulary,
) -> Report::CheckReportRow {
	let mut Resolved: Vec<String> = Vec::new();

	let mut Unresolved: Vec<String> = Vec::new();

	let mut Dangling: Vec<(String, String)> = Vec::new();

	let mut Evidence: Vec<(String, String)> = Vec::new();

	for Each in &Table.Entry {
		match Context
			.Shapes
			.get(&Each.Shape)
			.map(|Methods| Methods.contains(&Each.Method))
			.unwrap_or(false)
		{
			true => Resolved.push(Each.Key.clone()),

			false => Unresolved.push(Each.Key.clone()),
		}

		match Vocabulary.Resolve(&Each.Wire) {
			Some(Proof) => {
				Evidence.push((Each.Key.clone(), Proof));
			},

			None => {
				Dangling.push((Each.Key.clone(), Each.Wire.clone()));
			},
		}
	}

	Report::CheckReportRow { Dangling, Evidence, Resolved, Unresolved }
}

use crate::Relay::{
	Check::{Report, Vocabulary},
	Record::Table,
	Source::MainContext,
};
