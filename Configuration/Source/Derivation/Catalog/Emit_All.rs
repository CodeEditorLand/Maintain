//! # Derivation::Catalog::Emit_All: emit every registered domain sequentially
//!
//! ## Contract
//!
//! - `Fn(Machine, Root) -> Vec<(ID, Result<Vec<Emitted>, Error>)>`: derives and writes every domain sequentially through `Machine::Emit`.
//!
//! ## Limits
//!
//! - Several domains publish to the single-writer store and shared generated trees, so concurrency is deliberately excluded.

/// Derive every registered domain and write each domain's artifacts
/// write-if-changed through `Machine::Emit`. Stays sequential: several
/// domains publish typed rows to the single-writer store and emit into shared
/// generated trees, so concurrent writes would contend on the store writer
/// lock and artifact paths.
pub fn Fn(
	Machine: &Machine,

	Root: &Path,
) -> Vec<(&'static str, Result<Vec<Emitted>, Error>)> {
	All()
		.into_iter()
		.map(|Entry| (Entry.ID, (Entry.Emit)(Machine, Root)))
		.collect()
}

use std::path::Path;

use Hosted::Derivation::{Emitted, Error, Machine};

use super::All::Fn as All;
