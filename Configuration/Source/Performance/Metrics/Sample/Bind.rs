//! # Performance::Metrics::Sample::Bind: attach shared cache layout and shard provenance rows to one sample
//!
//! ## Contract
//!
//! - `Cache_Layout(Root, Sample::Input::Struct) -> Sample::Input::Struct`:
//!   attach the shared cache layout rows at `Root` to one sample.
//! - `Shard_Provenance(Root, Sample::Input::Struct) -> Sample::Input::Struct`:
//!   attach the current per-shard `Store::Shard` Merkle roots to one sample.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// Attach the shared cache layout rows at `Root` to one sample.
pub(crate) fn Cache_Layout(
	Root: &std::path::Path,
	mut Sample: Sample,
) -> Sample {
	Sample.Cache_Layout = Cache_Layout_Rows(Root);

	Sample
}

/// Attach the current per-shard Store::Shard Merkle roots to one sample.
pub(crate) fn Shard_Provenance(
	Root: &std::path::Path,
	mut Sample: Sample,
) -> Sample {
	if let Ok((Roots, Root_All)) = crate::Provenance::Shard::Snapshot(Root) {
		Sample.Shard_Roots = Roots;

		Sample.Shard_Root_All = Root_All;
	}

	Sample
}

use crate::Performance::Metrics::{
	Cache::Layout::Rows as Cache_Layout_Rows,
	Sample::Input::Struct as Sample,
};
