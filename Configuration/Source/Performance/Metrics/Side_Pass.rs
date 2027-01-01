//! # Performance::Metrics::Side_Pass: Rest Fact side-pass cache metrics row
//!
//! ## Contract
//!
//! - `Row`: typed metrics row for the latest Rest Fact side-pass cache pass:
//!   `Hits`, `Misses`, `Derived`, `Published` and `Pruned`.
//! - `From<&SidePassCache::Summary>`: projects the Rest-owned summary without
//!   recomputing counters.
//!
//! ## Limits
//!
//! - Process-local snapshot of the latest Rest Fact pass; absent before any
//!   pass records one and never persisted across processes.

/// Rest Fact side-pass cache hits/misses/derived/published/pruned.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Row {
	/// Verified cache hits whose derivation and publish were skipped.
	pub Hits: u64,

	/// Cache misses that ran the derivation and publish path.
	pub Misses: u64,

	/// Side-pass derivations executed (including re-derived Catalog fallback).
	pub Derived: u64,

	/// Side-pass kinds published by a committed batched transaction.
	pub Published: u64,

	/// Cache entries, temp files and objects removed by pruning.
	pub Pruned: u64,
}

impl From<&SidePassCache::Summary> for Row {
	fn from(Value: &SidePassCache::Summary) -> Self {
		Row {
			Hits: Value.Hits,

			Misses: Value.Misses,

			Derived: Value.Derived,

			Published: Value.Published,

			Pruned: Value.Pruned,
		}
	}
}

use Rest::CLI::Run::Inspect::Fact::SidePassCache;
