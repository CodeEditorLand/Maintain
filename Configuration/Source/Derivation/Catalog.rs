//! # Derivation::Catalog: the one registry of shared compile-time domains
//!
//! ## Contract
//!
//! - `Entry { ID, Version, Description, Ledger, Run, Emit, Check }`: one
//!   registered domain. Identity, version, description and the
//!   generation-ledger projection come from
//!   `::GeneratorRegistry::Derivation::Derivations::Fn()`; this module owns only the typed
//!   behaviour adapters (`Behavior::List::Fn`: Run/Emit/Check closures and the
//!   implemented domain id/version accessors).
//! - `All()`: every `Registry::Derivations()` row paired with its behaviour, in
//!   registry order. A registry row without behaviour still appears (with
//!   failing fallbacks) so `Registry::Drift::Validate::Fn()` reports
//!   `MissingBehavior` instead of silently dropping the domain.
//! - `Ledger_Findings(Root)` delegates to
//!   `Registry::Drift::Findings::Fn(Root)`, the strict check that the published
//!   `DerivedGenerationRegistry` rows in `Target/Knowledge.redb` equal the
//!   typed `Registry` tables.
//! - `Validate()` delegates to `Registry::Drift::Validate::Fn()`: structural
//!   and cross-table checks including behavior domain id/version drift.
//! - `Shared_Machine()`, `Run_All`, `Emit_All`, `Check_All`, `Emit_One`,
//!   `Check_One` and `Find` keep their previous semantics; no parallel JSON
//!   registry or ledger projection lives here (the typed
//!   `Registry::Projection::Rows()` rows are the one published projection).
//! - `Emit_Domain` / `Check_Domain`: each derivation stage probes the shared
//!   stage cache with the derivation key. Artifact-bearing stages record their
//!   emitted files; zero-artifact stages record the verified
//!   `derivation:<Domain>#Output` digest row from `Hosted::Derivation`, so a
//!   marker only hits while the freshly derived output matches and an
//!   identity-only marker never hides a newly declared artifact. A
//!   zero-artifact domain with no verifiable output identity stays uncached and
//!   reports `Uncached` / `Always_Run`.
//!
//! ## Limits
//!
//! - Domains that need inputs beyond a repository root (for example NLS locale
//!   overrides) are registered with their default options; callers that need
//!   other inputs call `Machine::Derive::<Domain>` directly.
//! - The ledger rows are projected from the typed `Registry` tables (artifact
//!   derivations author their `Ledger_Row`; generator-section derivations
//!   project the single `Generators()` row); update `Registry.rs`/`Registry/`
//!   (never a generated copy) and publish the `DerivedGenerationRegistry` rows
//!   with `Maintain Build` or `Maintain Regenerate`.
//!
//! ## Hierarchy
//!
//! - `Entry_Row`: the public entry `Struct` (aliased as `Entry` for the
//!   historical public path).
//! - `Behavior`: `Struct`, `List` and the `Core`, `Provenance`, `Tools`,
//!   `Codegen`, `Policy`, `Product` category routers with one behavior adapter
//!   leaf per catalog row.
//! - `Run`: the run-helper category routers with one `Fn` leaf per named
//!   `Run_*` helper.
//! - `Emit_Domain`, `Check_Domain`, `Missing`: the shared stage-cache bodies and
//!   the missing-behavior fallbacks, one function per leaf.
//! - `All`, `Find`, `IDs`, `Run_All`, `Emit_All`, `Check_All`, `Emit_One`,
//!   `Check_One`, `Behavior_Domain_IDs`, `Ledger_Findings`, `Validate`,
//!   `Shared_Machine`, `Root`: one leaf per public helper; the unchanged public
//!   functions below route to those leaves and preserve every historical path.
//! - `Test`: one leaf per stage-cache test plus the shared fixtures.
//!
//! Schema index: this router declares its children and keeps only the public
//! compatibility wrappers; each child owns its contract and implementation.

pub mod Entry_Row;

pub mod Shared_Machine;

pub mod IDs;

pub mod Behavior;

pub mod Behavior_Domain_IDs;

pub mod Run;

pub mod Run_All;

pub mod Emit_Domain;

pub mod Emit_All;

pub mod Emit_One;

pub mod Check_Domain;

pub mod Check_All;

pub mod Check_One;

pub mod Missing;

pub mod All;

pub mod Find;

pub mod Ledger_Findings;

pub mod Validate;

pub mod Root;

#[cfg(test)]
mod Test;

/// One registered derivation domain.
pub type Entry = Entry_Row::Struct;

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
pub fn Shared_Machine() -> &'static Machine { Shared_Machine::Fn() }

/// Every registered domain id in catalog order.
pub fn IDs() -> Vec<&'static str> { IDs::Fn() }

/// Every registered domain, built from `Registry::Derivations()` and paired
/// with its typed behaviour.
pub fn All() -> Vec<Entry> { All::Fn() }

/// The implemented domain ids and versions of every behavior adapter, for
/// `Registry::Drift::Validate::Fn()` drift checks.
pub fn Behavior_Domain_IDs() -> Vec<(&'static str, &'static str, &'static str)>
{
	Behavior_Domain_IDs::Fn()
}

/// Compare the published `DerivedGenerationRegistry` rows with the typed
/// registry tables; delegates to the strict registry check. Read-only.
pub fn Ledger_Findings(Root: &Path) -> Vec<Finding> {
	Ledger_Findings::Fn(Root)
}

/// Structural and cross-table validation of the registry; delegates to
/// `Registry::Drift::Validate::Fn()`.
pub fn Validate() -> Vec<Finding> { Validate::Fn() }

pub fn Run_All(
	Machine: &Machine,

	Root: &Path,
) -> Vec<(&'static str, Result<Certificate, Error>)> {
	Run_All::Fn(Machine, Root)
}

/// Look up one registered row by its stable domain id.
pub fn Find(ID: &str) -> Option<Entry> { Find::Fn(ID) }

/// Derive every registered domain and write each domain's artifacts
/// write-if-changed through `Machine::Emit`. Stays sequential: several
/// domains publish typed rows to the single-writer store and emit into shared
/// generated trees, so concurrent writes would contend on the store writer
/// lock and artifact paths.
pub fn Emit_All(
	Machine: &Machine,

	Root: &Path,
) -> Vec<(&'static str, Result<Vec<Emitted>, Error>)> {
	Emit_All::Fn(Machine, Root)
}

/// Derive every registered domain and report stale or missing artifact paths
/// without writing anything.
pub fn Check_All(
	Machine: &Machine,

	Root: &Path,
) -> Vec<(&'static str, Result<Vec<String>, Error>)> {
	Check_All::Fn(Machine, Root)
}

/// Emit one registered domain by id; `None` when the id is not registered.
pub fn Emit_One(
	ID: &str,

	Machine: &Machine,

	Root: &Path,
) -> Option<Result<Vec<Emitted>, Error>> {
	Emit_One::Fn(ID, Machine, Root)
}

/// Check one registered domain by id; `None` when the id is not registered.
pub fn Check_One(
	ID: &str,

	Machine: &Machine,

	Root: &Path,
) -> Option<Result<Vec<String>, Error>> {
	Check_One::Fn(ID, Machine, Root)
}

/// Convenience root type for callers that hold a repository path.
pub fn Root(Path: &Path) -> PathBuf { Root::Fn(Path) }

use std::path::{Path, PathBuf};

use Hosted::Derivation::{Certificate, Emitted, Error, Finding, Machine};
