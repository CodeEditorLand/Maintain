//! # Facts::Prelude: the shared-derivation prelude that keeps Rest facts fresh
//!
//! ## Contract
//!
//! - `Prelude` is a unit struct implementing `Hosted::Derivation::Prelude`;
//!   `Prepare(Domain)` resolves the Land root through `Runtime::Root` and calls
//!   `Facts::Ensure::Auto`, so every derivation attempt first verifies the fact
//!   snapshot and regenerates stale facts before the domain fingerprint is
//!   computed (the refreshed bytes then enter the content-addressed key).
//! - `MUST` be idempotent and thread-safe: `Ensure::Auto` memoizes freshness
//!   per process and serializes regeneration with an in-process mutex and a
//!   cross-process lock.
//! - While a thread is inside `Facts::Read_Only`, `Prepare` only verifies and
//!   fails with the regeneration instruction on stale facts; it never writes.
//! - Refuses a stale/unregenerable fact tree or an unresolvable root as a
//!   `Hosted::Derivation::Error` naming `Facts.Prelude`; the derivation is
//!   aborted before any key is computed.
//!
//! ## Limits
//!
//! - It writes only facts (through the existing Rest generator), never
//!   derivation outputs or caches.
//! - The prelude runs for every domain on a machine constructed with it, even
//!   domains that do not read facts; the memo makes the second and later calls
//!   a manifest-digest comparison.

/// The fact freshness prelude.
pub struct Prelude;

impl Hosted::Derivation::Prelude for Prelude {

	fn Prepare(&self, _Domain:&str) -> Result<(), Hosted::Derivation::Error> {
		let Root = crate::Runtime::Root::Fn::Fn().map_err(|Why| {
			Hosted::Derivation::Error::Input(
				"Facts.Prelude",

				format!("cannot resolve Land root: {Why}"),
			)
		})?;

		crate::Facts::Ensure::Auto(&Root).map(|_| ()).map_err(|Why| {
			Hosted::Derivation::Error::Input("Facts.Prelude", Why)
		})
	}
}
