//! # Mine::Unclaimed: unclaimed mined motifs in review order
//!
//! ## Contract
//!
//! - `Fn(<Mined>) -> Vec<&Store::Knowledge::Mined::Type>`: unclaimed motifs in
//!   review order: rank, production before test, frequency, modules, name.
//! - `MUST` keep only unclaimed rows (mechanism: the `!Each.Claimed` filter).
//! - `MUST` sort by rank, test sample, descending count, descending modules,
//!   motif name (mechanism: `sort_by_cached_key`).
//!
//! ## Limits
//!
//! - Borrows the mined rows; the returned order is stable but not by ID.

/// The unclaimed mined motifs in review order: declaration-shaped first, then
/// production samples before test samples, then by frequency, modules, name.
pub fn Fn(
	Mined: &[Store::Knowledge::Mined::Type],
) -> Vec<&Store::Knowledge::Mined::Type> {

	let mut Open: Vec<&Store::Knowledge::Mined::Type> =
		Mined.iter().filter(|Each| !Each.Claimed).collect();

	Open.sort_by_cached_key(|Each| {
		(
			super::Rank::Fn(&Each.Motif),

			super::TestSample::Fn(&Each.Sample),

			std::cmp::Reverse(Each.Count),

			std::cmp::Reverse(Each.Modules),

			Each.Motif.clone(),
		)
	});

	Open
}
