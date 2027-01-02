//! # Derivation::Catalog::Check_All: check every registered domain without writing
//!
//! ## Contract
//!
//! - `Fn(Machine, Root) -> Vec<(ID, Result<Vec<String>, Error>)>`: checks every domain read-only under `Facts::Read_Only`, concurrently in catalog order with sequential fallback.
//!
//! ## Limits
//!
//! - Writes nothing; each worker enters the read-only guard.

/// Derive every registered domain and report stale or missing artifact paths
/// without writing anything.
pub fn Fn(
	Machine: &Machine,

	Root: &Path,
) -> Vec<(&'static str, Result<Vec<String>, Error>)> {
	// A Check is read-only: the shared machine's `Facts::Prelude` must verify
	// facts and refuse stale ones, never auto-regenerate them. The guard is
	// thread-local, so every parallel worker enters it itself; the checks are
	// pure reads over the thread-safe machine and settle in catalog order.
	let _Read_Only = ::Facts::Read_Only::Enter();

	let Entries = All();

	let Settled: Vec<(&'static str, Result<Vec<String>, Error>)> =
		::Runtime::Pool::Ordered::Fn::Fn(&Entries, |Entry| {
			let _Read_Only = ::Facts::Read_Only::Enter();

			Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>((
				Entry.ID,
				(Entry.Check)(Machine, Root),
			))
		})
		.unwrap_or_else(|_| {
			Entries
				.iter()
				.map(|Entry| (Entry.ID, (Entry.Check)(Machine, Root)))
				.collect()
		});

	Settled
}

use std::path::Path;

use Hosted::Derivation::{Error, Machine};

use super::All::Fn as All;
