//! # Derivation::Catalog::Run_All: run every registered domain concurrently in catalog order
//!
//! ## Contract
//!
//! - `Fn(Machine, Root) -> Vec<(ID, Result<Certificate, Error>)>`: runs every `All` row through `Runtime::Pool::Ordered` and settles in catalog order, falling back to sequential on pool failure.
//!
//! ## Limits
//!
//! - Runs are pure `Machine::Derive` over the shared machine; no writes.

pub fn Fn(
	Machine: &Machine,

	Root: &Path,
) -> Vec<(&'static str, Result<Certificate, Error>)> {
	// Every `Run` is a pure `Machine::Derive` over the thread-safe shared
	// machine (short-lived locks around memo/stats/store records, never held
	// across domain compute), so the domains run concurrently on the shared
	// Maintain rayon pool and settle in catalog order.
	let Entries = All();

	let Settled: Vec<(&'static str, Result<Certificate, Error>)> =
		::Runtime::Pool::Ordered::Fn::Fn(&Entries, |Entry| {
			Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>((
				Entry.ID,
				(Entry.Run)(Machine, Root),
			))
		})
		.unwrap_or_else(|_| {
			Entries
				.iter()
				.map(|Entry| (Entry.ID, (Entry.Run)(Machine, Root)))
				.collect()
		});

	Settled
}

use std::path::Path;

use Hosted::Derivation::{Certificate, Error, Machine};

use super::All::Fn as All;
