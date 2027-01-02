//! # Registry::Codegen::Help: codegen verb name and description rows in enum order
//!
//! ## Contract
//!
//! - `Fn()`: every verb spelling with its registry description sorted by
//!   `Enum_Order`; enum doc comments must equal these rows.
//!
//! ## Limits
//!
//! - Derived from `Codegen::Verbs::Fn`; no second help table.

/// Codegen help rows: every verb spelling with its registry description in
/// enum order. `Registry::Codegen::Table::VerbTable::Enum` doc comments must equal these.
pub fn Fn() -> Vec<(&'static str, &'static str)> {
	let mut Rows: Vec<&'static Verb::Struct> = Verbs::Fn().iter().collect();

	Rows.sort_by_key(|Each| Each.Enum_Order);

	Rows.into_iter().map(|Each| (Each.Name, Each.Description)).collect()
}

use super::{Verb, Verbs};
