//! # Derive::Track::Extract::Compare: The disagreement between what each domain claims and what it implements.
//!
//! ## Contract
//!
//! - `Fn`: the disagreement between what each domain claims and what it
//!   implements.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Track::Extract`; the parent module owns the shared
//!   contract.

/// The disagreement between what each domain claims and what it implements.
pub fn Fn(Domains:&[Domain::Struct]) -> Vec<Selection::Struct> {
	let mut Selections:Vec<Selection::Struct> = Vec::new();

	for Domain in Domains {
		let Claimed:Vec<String> = Domain
			.Predicate
			.iter()
			.filter_map(|Each| {
				match Each {
					Predicate::Enum::Exact(Text) => Some(Text.clone()),

					_ => None,
				}
			})
			.collect();

		let Implemented = Domain.Operation.clone();

		let Unimplemented:Vec<String> = Claimed
			.iter()
			.filter(|Text| !Implemented.iter().any(|Value| Value == *Text))
			.cloned()
			.collect();

		let Unclaimed:Vec<String> = Implemented
			.iter()
			.filter(|Text| {
				!Domain.Predicate.iter().any(|Form| Accepts(Form, Text))
			})
			.cloned()
			.collect();

		Selections.push(Selection::Struct {
			Claimed,

			Domain:Domain.Name.clone(),

			Implemented,

			Unclaimed,

			Unimplemented,
		});
	}

	Selections
}

#[path = "Compare/Accepts.rs"]
pub mod Accepts;

use crate::Derive::Track::Extract::Compare::Accepts::Fn as Accepts;
use crate::Derive::Track::Project::{Domain, Predicate, Selection};
