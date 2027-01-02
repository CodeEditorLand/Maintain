//! # Derivation::Catalog::Shared_Machine: process-wide shared derivation machine
//!
//! ## Contract
//!
//! - `Fn() -> &'static Machine`: one shared machine carrying `Facts::Prelude` and the optional persistent `Hosted::Derivation::FileStore` selected by `LAND_DERIVER_CACHE` policy.
//!
//! ## Limits
//!
//! - The `Catalog::Shared_Machine()` router preserves the public path; this leaf owns the initialization.

/// Process-wide shared machine so memoization and stats survive convenience
/// calls. It carries the `Facts::Prelude` so every catalog derivation checks
/// and auto-regenerates Rest facts before its fingerprint; callers with custom
/// stores or preludes construct their own `Machine`.
///
/// With `LAND_DERIVER_CACHE=auto` the shared machine also carries a persistent
/// `Hosted::Derivation::FileStore` at `<cache root>/store` (the same root the
/// incremental fingerprint and digest cache resolves from
/// `LAND_DERIVER_CACHE_DIR`): a domain whose base key already has a stored
/// typed output returns that value without recomputing, and `Emit`/`Check`
/// still render and compare every artifact from it. `off` (the default) and
/// `verify` keep the memory-only machine: `verify` recomputes the domain and
/// audits the fingerprint/digest cache, while `off` reads no cache at all.
pub fn Fn() -> &'static Machine {
	static SHARED: std::sync::OnceLock<Machine> = std::sync::OnceLock::new();

	SHARED.get_or_init(|| {
		use Hosted::Derivation::Incremental::{Mode, Policy};

		let Prelude: std::sync::Arc<dyn Hosted::Derivation::Prelude> =
			std::sync::Arc::new(::Facts::Prelude::Prelude);

		let Policy = Policy::From_Env();

		match (Policy.Mode, Policy.Root) {
			(Mode::Auto, Some(Root)) => {
				Machine::With_Prelude_And_Store(Prelude, {
					let Eliminated: std::sync::Arc<
						dyn Hosted::Derivation::Store,
					> = std::sync::Arc::new(
						Hosted::Derivation::FileStore::New(Root.join("store")),
					);

					Eliminated
				})
			},

			_ => Machine::With_Prelude(Prelude),
		}
	})
}

use Hosted::Derivation::Machine;
