//! # Derive::Relay::Check::Validate: Validate every table key against the generated `MainThreadProtocol` inventory and every value against the
//!
//! ## Contract
//!
//! - `Fn`: Validate every table key against `MainContext` and every value
//!   against the
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Check`; the parent module owns the shared
//!   contract.

/// Validate every table key against the generated `MainThreadProtocol`
/// inventory and every value against the wire vocabulary.
pub fn Fn(
	Table:&Table::Struct,

	Context:&MainContext::Struct,

	Vocabulary:&Vocabulary::Struct,
) -> Report::Struct {

	let mut Resolved:Vec<String> = Vec::new();

	let mut Unresolved:Vec<String> = Vec::new();

	let mut Dangling:Vec<(String, String)> = Vec::new();

	let mut Evidence:Vec<(String, String)> = Vec::new();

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

	Report::Struct { Dangling, Evidence, Resolved, Unresolved }
}

use crate::Derive::Relay::{
	Check::{Report, Vocabulary},
	Record::Table,
	Source::MainContext,
};
