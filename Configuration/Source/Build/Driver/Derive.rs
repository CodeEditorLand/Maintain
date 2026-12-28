//! # Build::Driver::Derive: derive and store every generated mirror before a build
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<()>`: the one build-integral derivation hook.
//!   It runs, in order:
//!   1. `Facts::Ensure::Auto_Gated` so the Rest fact snapshot the derivations
//!      read is current first;
//!   2. `Codegen::Engine::All::Fn::Fn(LandRoot, false)` with writes enabled
//!      (every `Codegen::Engine::All::Operations::Const` generator, including
//!      `MainThreadProtocol`), printing one `derived` line per generator that
//!      changed;
//!   3. every `Derivation::Catalog::All()` domain through
//!      `(Entry.Emit)(Catalog::Shared_Machine(), LandRoot)` (write-if-changed,
//!      atomic through `Machine::Emit`), printing one `derived` line per
//!      artifact that changed. `BuildOnly` domains (`Store.Freeze.Platform`,
//!      `Maintain.TestBuildContract`) are certificates for the build itself,
//!      not repository artifacts, so they are not written here; their `Run`
//!      stays reached by `Gate::Derivation::Fn`. `Maintain.Provenance` digests
//!      every other ledger row's outputs, so it is emitted after every other
//!      domain;
//!   3b. `StateAuthority::Publish(LandRoot)` — publishes the derived
//!      StateAuthority rows into the redb derived-knowledge store
//!      (`Target/Knowledge.redb`) after the TS projection is emitted;
//!   4. `Build::Driver::Integrality::Fn(LandRoot)` — the static reachability
//!      check that the normal build graph still reaches every registered
//!      generator, catalog domain, gate row and validator;
//!   5. `Gate::Fn()` — the shared gate harness (`CodegenCheck`, the generation
//!      ledger checks, `TemplateCheck`, `Gate::Derivation::Fn` with
//!      `ValidationHarnessCheck` over the whole `Validate::Registry::All`
//!      registry) — and fails the build on the first failed outcome.
//! - `MUST` derive every mirror from the tree's own declarations before the
//!   build consumes it, so no mirror is hand-edited or hand-synced (mechanism:
//!   the one `Codegen::Engine::All::Fn::Fn` call plus the `Catalog::All()` emit
//!   loop).
//! - `MUST` be idempotent: a second run over an unchanged tree changes nothing
//!   (mechanism: every generator compares bytes before writing).
//! - `MUST` fail the build when a registered derivation, gate row or validator
//!   is no longer reachable from this hook (mechanism:
//!   `Build::Driver::Integrality::Fn`).
//! - `MUST NOT` run on a dry run; the caller gates it (mechanism: no flag; the
//!   caller decides).
//!
//! ## Limits
//!
//! - Does not cover the Water-emitted Rust trees or Rest's generated facts;
//!   those producers emit during their own runs (`Facts::Ensure` runs the Rest
//!   fact generator first).
//! - Does not choose the catalog order; `Derivation::Catalog::All()` owns it.
//! - Because: a generator, derivation, codegen step or gate that has to be run
//!   by hand is not finished; the build system is the only producer and the
//!   only gate, so a clean checkout builds and validates without a human or an
//!   agent running a generator first.

/// Derive and store every generated mirror the build consumes, then gate it.
///
/// # Errors
///
/// Returns the first generator's or catalog domain's failure, naming the
/// operation, or `Enum::Refused` naming every failed gate outcome.
pub fn Fn(LandRoot:&Path) -> Type<()> {
	// Every mirror below is derived from the tree; the Rest fact snapshot it
	// reads must be current first (auto-regenerated when stale). `Auto_Gated`
	// is `Auto` unless the opt-in `Reactor` feature + `LAND_REACTOR_FACTS`
	// route the ensure through `Facts::Proactor::Ensure_Sync`.
	crate::Facts::Ensure::Auto_Gated(LandRoot)
		.map_err(crate::Runtime::Error::Enum::Refused)?;

	let Changed = crate::Codegen::Engine::All::Fn::Fn(LandRoot, false)?;

	for Name in Changed {
		println!("derived\t{}\tchanged", Name);
	}

	// Catalog domains: every `Hosted::Derivation` domain registered in the one
	// catalog is emitted by the build itself, write-if-changed through the
	// shared machine, in catalog order. Registration in `Catalog::All()` is the
	// only step a new domain needs to become build-integral.
	//
	// The provenance manifest digests every other ledger row's outputs, so it
	// is emitted after every other domain, whichever slot the catalog gives it.
	let Machine = crate::Derivation::Catalog::Shared_Machine();

	let mut Provenance = None;

	for Entry in crate::Derivation::Catalog::All() {
		// Build-only certificates belong to the build, not the repository.
		if Entry.Ledger.Policy == "BuildOnly" {
			continue;
		}

		if Entry.ID == "Maintain.Provenance" {
			Provenance = Some(Entry);

			continue;
		}

		Emit_Entry(Entry, Machine, LandRoot)?;
	}

	if let Some(Entry) = Provenance {
		Emit_Entry(Entry, Machine, LandRoot)?;
	}

	// Derived-knowledge rows: publish the StateAuthority rows into the redb
	// derived store (`Target/Knowledge.redb`) after the artifacts are emitted,
	// so consumers read the typed rows the same build just derived.
	crate::StateAuthority::Publish(LandRoot).map_err(|Why| {
		crate::Runtime::Error::Enum::Refused(format!(
			"Maintain.StateAuthority: {Why}"
		))
	})?;

	// Static reachability: fail before the gate when this hook stops reaching
	// a registered generator, catalog domain, gate row or validator.
	crate::Build::Driver::Integrality::Fn(LandRoot)
		.map_err(crate::Runtime::Error::Enum::Refused)?;

	// The shared gate harness runs before packaging: codegen freshness (dry
	// run), the generation ledger and provenance checks, template/profile
	// checks, `Gate::Derivation::Fn` and through it the whole `Validate`
	// registry (`ValidationHarnessCheck`). A failed row fails the build.
	let mut Failed:Vec<String> = Vec::new();

	for Outcome in crate::Gate::Fn() {
		if !Outcome.Passed {
			Failed.push(format!("{}: {}", Outcome.Name, Outcome.Detail));
		}
	}

	if !Failed.is_empty() {
		return Err(crate::Runtime::Error::Enum::Refused(format!(
			"build gate failed: {}",
			Failed.join("; ")
		)));
	}

	Ok(())
}

/// Emit one catalog domain write-if-changed and print each artifact that
/// changed.
///
/// # Errors
///
/// Returns `Enum::Refused` naming the domain when its derivation or write
/// fails.
fn Emit_Entry(
	Entry:crate::Derivation::Catalog::Entry,

	Machine:&Hosted::Derivation::Machine,

	LandRoot:&Path,
) -> Type<()> {
	let Emitted = (Entry.Emit)(Machine, LandRoot).map_err(|Why| {
		crate::Runtime::Error::Enum::Refused(format!("{}: {Why}", Entry.ID))
	})?;

	for Each in Emitted {
		if Each.Changed {
			println!("derived\t{}\tchanged\t{}", Entry.ID, Each.Path.display());
		}
	}

	Ok(())
}

use std::path::Path;

use crate::Runtime::Error::Result::Type;
