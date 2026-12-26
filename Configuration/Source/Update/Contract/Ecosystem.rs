//! # Update::Contract::Ecosystem: which ecosystem one run covers
//!
//! ## Contract
//!
//! - `Fn(<Targets>, <Scope>) -> Vec<Manifest::Struct>`: the manifests one scope
//!   covers, in discovery order, filtered by `Keep::Fn`.
//! - `MUST` ask `Keep::Fn` the membership question so a filtered plan and the
//!   printed scope table agree (mechanism: single predicate).
//! - Refuses a string ecosystem: ecosystems are `Manifest::Kind::Enum`
//!   (mechanism: type).
//!
//! ## Limits
//!
//! - Decides membership only; it never says what a run does.
//! - Does not add an `All` variant: an absent `Scope` already means every
//!   ecosystem.
//!
//! Cohesive mechanism: `Keep::Fn` and `Fn` share the one membership
//! predicate; splitting would let the plan filter and the scope table
//! disagree.

pub mod Keep {
	//! # Update::Contract::Ecosystem::Keep: whether one ecosystem is in scope
	//!
	//! ## Contract
	//!
	//! - `Fn(<Each>, <Scope>) -> bool`: whether a run scoped to `Scope`
	//!   includes `Each`; `None` includes every ecosystem.
	//! - `MUST` treat `None` as every ecosystem rather than a second `All`
	//!   variant (mechanism: `match`).
	//! - Refuses a string ecosystem: both sides are `Manifest::Kind::Enum`
	//!   (mechanism: type).
	//!
	//! ## Limits
	//!
	//! - Decides membership only; it never says what a run does.
	//! - Does not keep its own ecosystem list: `Manifest::Kind` is the one
	//!   closed set.

	/// Whether a run scoped to `Scope` includes `Each`.
	pub fn Fn(Each:Kind::Enum, Scope:Option<Kind::Enum>) -> bool {
		match Scope {
			Some(Only) => Only == Each,

			None => true,
		}
	}

	use crate::Manifest::Kind;
}

/// The manifests one scope covers, in discovery order.
pub fn Fn(
	Targets:&[crate::Manifest::Struct],

	Scope:Option<Kind::Enum>,
) -> Vec<crate::Manifest::Struct> {

	let mut Out:Vec<crate::Manifest::Struct> = Vec::new();

	for Target in Targets {
		if Keep::Fn(Target.Kind, Scope) {
			Out.push(Target.clone());
		}
	}

	Out
}

use crate::Manifest::Kind;
