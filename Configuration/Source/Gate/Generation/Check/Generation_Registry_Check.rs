//! # Gate::Generation::Check::Generation_Registry_Check: the generation registry check: every discovered generator, derivation artifact and Element build script appears once with existing source and metadata
//!
//! ## Contract
//!
//! - `Fn`: The generation registry check: every discovered generator,
//!   derivation artifact and Element build script appears once with an existing
//!   source and `Renderers`/`Mechanism`/`Language` metadata, no stale row, one
//!   producer per output and owner roots spelled through
//!   `Common::Surface::Path`.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::Check`; the parent module owns the shared
//!   contract.

/// The generation registry check: every discovered generator, derivation
/// artifact and Element build script appears once with an existing source and
/// renderer/mechanism/language metadata, every typed emission exemption and
/// baseline row names a registered source, no row is stale, producers are
/// unique and owner roots are spelled through `Common::Surface::Path`.
pub fn Fn() -> Result<(), String> {
	crate::Gate::Generation::At::Generation_Registry_Check_At::Fn(
		&crate::Gate::Generation::Discover::Generation_Root::Fn()?,
	)
}

#[cfg(test)]
mod Test {
	#[test]
	fn generation_registry_matches_discovered_generators() {
		super::Fn().expect("generation registry check");
	}
}
