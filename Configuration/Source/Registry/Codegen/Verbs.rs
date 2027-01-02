//! # Registry::Codegen::Verbs: every codegen verb row in clap enum order
//!
//! ## Contract
//!
//! - `Fn()`: returns the one `VerbTable::Rows` slice with `Enum_Order` filled
//!   from each row's 1-based position.
//!
//! ## Limits
//!
//! - Reads the authored table only; never runs a generator.

/// Every `Registry::Codegen::Table::VerbTable::Enum` variant in clap enum order.
pub fn Fn() -> &'static [Verb::Struct] {
	static CELL: std::sync::OnceLock<Vec<Verb::Struct>> =
		std::sync::OnceLock::new();

	CELL.get_or_init(|| {
		Table::VerbTable::Rows
			.iter()
			.enumerate()
			.map(|(Index, Row)| {
				let mut Each = *Row;

				Each.Enum_Order = (Index + 1) as u8;

				Each
			})
			.collect()
	})
	.as_slice()
}

use super::{Table, Verb};
