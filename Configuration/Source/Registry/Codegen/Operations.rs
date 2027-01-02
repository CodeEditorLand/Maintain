//! # Registry::Codegen::Operations: codegen operations in build order
//!
//! ## Contract
//!
//! - `Fn()`: returns the `(name, operation)` pairs whose `Operation_Order` is
//!   set, sorted by that order.
//!
//! ## Limits
//!
//! - Derived from `Codegen::Verbs::Fn`; no second operation list.

/// Codegen operations in build order as `(name, operation)` pairs.
pub fn Fn()
-> Vec<(&'static str, crate::Codegen::Engine::Verb::Enum)> {
	let mut Rows: Vec<&'static Verb::Struct> = Verbs::Fn()
		.iter()
		.filter(|Each| Each.Operation_Order.is_some())
		.collect();

	Rows.sort_by_key(|Each| Each.Operation_Order.unwrap_or(u8::MAX));

	Rows.into_iter().map(|Each| (Each.Name, Each.Enum)).collect()
}

use super::Verb;
use super::Verbs;
