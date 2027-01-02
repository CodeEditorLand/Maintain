//! # Format::Model::Show::Order: The order the per-pass counts print in.
//!
//! ## Contract
//!
//! - `Const`: the order the per-pass counts print in, derived from the
//!   `Show_Order` column of the one pass declaration (`Kind::Pass::Rows`).
//!
//! ## Limits
//!
//! - One leaf of `Format::Model::Show`; the parent module owns the shared
//!   contract. The order is computed once from the pass declaration, so a pass
//!   row names its report position and no second list restates the passes.

/// The order the per-pass counts print in.
pub static Const: LazyLock<Vec<Kind::FormatKindEnum>> = LazyLock::new(|| {
	let mut Rows: Vec<(u8, Kind::FormatKindEnum)> = crate::Kind::Pass::Rows
		.iter()
		.map(|Each| (Each.Show_Order, Each.Kind))
		.collect();

	Rows.sort_by_key(|Each| Each.0);

	Rows.into_iter().map(|Each| Each.1).collect()
});

use std::sync::LazyLock;

use crate::Kind;
