//! # Build::Driver::Derive: derive and store every generated mirror before a build
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<()>`: the one build-integral derivation hook.
//!   It runs, in order:
//!   0. `Build::Order::Check` derives the producer/stage dependency graph from
//!      the ownership map and generation declarations and refuses cycles or new
//!      unowned generated inputs before any emit below runs;
//!   1. `Facts::Ensure::Auto_Gated` so the Rest fact snapshot the derivations
//!      read is current first;
//!   2. `Codegen::Engine::All::Fn::Fn(LandRoot, false)` with writes enabled
//!      (every `Codegen::Engine::All::Operations::Const` generator, including
//!      `MainThreadProtocol`), printing one `derived` line per generator that
//!      changed;
//!   3. every `Derivation::Catalog::All()` domain through
//!      `(Entry.Emit)(Catalog::Shared_Machine(), LandRoot)` (write-if-changed,
//!      atomic through `Machine::Emit`), printing one `derived` line per
//!      artifact that changed. `BuildOnly` domains whose outputs are
//!      certificates for the build itself (`Store.Freeze.Platform`,
//!      `Maintain.TestBuildContract`) are not written here; their `Run` stays
//!      reached by `Gate::Derivation::Fn`. A `BuildOnly` row whose outputs are
//!      runtime rows in `Target/Knowledge.redb` (`Maintain.Provenance`) is
//!      still a build producer and is emitted here. Domain order is derived by
//!      `Build::Order` from declared inputs/outputs (dependencies first,
//!      independent domains in catalog order, aggregate producers such as
//!      `Maintain.Provenance` last);
//!   3b. `StateAuthority::Publish(LandRoot)` — publishes the derived
//!      StateAuthority rows into the redb derived-knowledge store
//!      (`Target/Knowledge.redb`) after the TS projection is emitted — then
//!      `Registry::Projection::Publish(LandRoot)` publishes the typed
//!      generation-registry rows (`DerivedGenerationRegistry`) for
//!      cross-Element consumers such as Exchange;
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
//! - Does not choose the catalog membership; `Derivation::Catalog::All()` owns
//!   membership and `Build::Order` derives the emission order from declared
//!   inputs/outputs.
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
	// Reject producer/stage cycles and new unowned generated inputs before any
	// facts refresh or generated artifact is emitted.
	let Order = crate::Build::Order::Check(LandRoot)
		.map_err(::Generator::Runtime::Error::Enum::Refused)?;

	// Every mirror below is derived from the tree; the Rest fact snapshot it
	// reads must be current first (auto-regenerated when stale). `Auto_Gated`
	// is `Auto` unless the opt-in `Reactor` feature + `LAND_REACTOR_FACTS`
	// route the ensure through `Facts::Proactor::Ensure_Sync`.
	crate::Facts::Ensure::Auto_Gated(LandRoot)
		.map_err(::Generator::Runtime::Error::Enum::Refused)?;

	let Changed = crate::Codegen::Engine::All::Fn::Fn(LandRoot, false)?;

	for Name in Changed {
		println!("derived\t{}\tchanged", Name);
	}

	// Catalog domains: every `Hosted::Derivation` domain registered in the one
	// catalog is emitted by the build itself, write-if-changed through the
	// shared machine. The order is derived by `Build::Order` from the
	// generation ledger's declared inputs/outputs: dependencies first,
	// independent domains in catalog order, and aggregate producers such as
	// `Maintain.Provenance` after every producer whose outputs they digest.
	let Machine = crate::Derivation::Catalog::Shared_Machine();

	// A `BuildOnly` row whose outputs live in the runtime derived store
	// (`Target/Knowledge.redb#...`) is still a build producer: its rows are
	// what consumers read, not a per-build certificate. Only `BuildOnly`
	// certificate rows (`Target/land-test/...`) are left to their gate.
	let Emits_Runtime_Store = |Each:&crate::Derivation::Catalog::Entry| {
		Each.Ledger
			.Outputs
			.iter()
			.any(|Output| Output.starts_with("Target/Knowledge.redb#"))
	};

	let Entries:Vec<crate::Derivation::Catalog::Entry> =
		crate::Derivation::Catalog::All()
			.into_iter()
			.filter(|Each| {
				Each.Ledger.Policy != "BuildOnly" || Emits_Runtime_Store(Each)
			})
			.collect();

	let Preferred:Vec<String> =
		Entries.iter().map(|Each| Each.ID.to_string()).collect();

	for ID in crate::Build::Order::Sort_Producers(&Order, &Preferred) {
		if let Some(Entry) = Entries.iter().find(|Each| Each.ID == ID.as_str())
		{
			Emit_Entry(*Entry, Machine, LandRoot)?;
		}
	}

	// Derived-knowledge rows: publish the StateAuthority rows into the redb
	// derived store (`Target/Knowledge.redb`) after the artifacts are emitted,
	// so consumers read the typed rows the same build just derived.
	crate::StateAuthority::Publish(LandRoot).map_err(|Why| {
		::Generator::Runtime::Error::Enum::Refused(format!(
			"Maintain.StateAuthority: {Why}"
		))
	})?;

	// Generation-registry rows: publish the typed registry projection into the
	// redb derived store so cross-Element consumers (Exchange Generation) read
	// the same rows this build derived and validated.
	crate::Registry::Projection::Publish(LandRoot).map_err(|Why| {
		::Generator::Runtime::Error::Enum::Refused(format!(
			"Maintain.Registry: {Why}"
		))
	})?;

	// Static reachability: fail before the gate when this hook stops reaching
	// a registered generator, catalog domain, gate row or validator.
	crate::Build::Driver::Integrality::Fn(LandRoot)
		.map_err(::Generator::Runtime::Error::Enum::Refused)?;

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
		return Err(::Generator::Runtime::Error::Enum::Refused(format!(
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
		::Generator::Runtime::Error::Enum::Refused(format!("{}: {Why}", Entry.ID))
	})?;

	for Each in Emitted {
		if Each.Changed {
			println!("derived\t{}\tchanged\t{}", Entry.ID, Each.Path.display());
		}
	}

	Ok(())
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::Type;
