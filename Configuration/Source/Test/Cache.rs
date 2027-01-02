//! # Test::Cache: test and scenario outcome cache maintenance over the shared
//! verification-ledger prune owner
//!
//! ## Contract
//!
//! - One outcome-ledger GC owner: the generic bounded prune, cross-owner
//!   invalidation and report type live in `Validate::Incremental`
//!   (`Prune`/`Prune_With_Dead`, `Invalidate_Stage`, `Invalidate_Cross_Owner`,
//!   `Cross_Owner_Changed`, `Prune_Report`, `Verification_Namespaces`,
//!   `Maximum_Entries`). `Test::Cache` re-exports that API and adds only the
//!   test-suite dead-row predicate; there is no second prune policy, count,
//!   telemetry record or cache sweep.
//! - `Prune(Root, Stage, Keep, Max_Entries)`: delegates to
//!   `Validate::Incremental::Prune_With_Dead` with the removed-suite predicate
//!   so test suite slots (`ts:<path>`, `vitest:<path>`,
//!   `rust-lib:<pkg>:<path>`) whose test file no longer exists are pruned in
//!   the same collection pass as corrupt/invalid markers, missing/corrupt
//!   report objects, `Keep` exclusions and the bounded oldest-first entry cap.
//!   `Prune_Except(Root, Excluded, ..)` adds the generic `Excluded` namespace
//!   filter and stays scenario/certificate-agnostic; Watch/Pipeline/CLI Gate
//!   generic maintenance calls `Prune_Maintenance_Except` with
//!   `Generic_Prune_Excluded_Namespaces` (Gate-owned + Validate-owned) so Gate
//!   slots are pruned once by `Gate::Incremental::Prune_Owned` and Validate
//!   slots once by `Validate::Prune_Ledger`. The generic owner emits the
//!   `Maintain.Verify.CachePrune` stage record and the
//!   `Land.VerificationCachePrune/1` report.
//! - `Invalidate_Stage` / `Invalidate_Cross_Owner` / `Cross_Owner_Changed`:
//!   re-exported from `Validate::Incremental`; Registry, Ownership,
//!   WorkspaceTopology, Template, Configuration, Validate Registry, Cargo
//!   manifest and `.config/land` changes invalidate every verification outcome,
//!   unrelated paths return zero.
//! - `Prune_Maintenance(Root, Max_Entries)` prunes `maintain-test` only with
//!   the removed test-suite path predicate and the manifest-based removed
//!   scenario predicate (`Scenario::Cache::Active_Names` / `Removed`: built-in
//!   identifiers plus repository scenario TOML definitions).
//!   `Prune_Maintenance_Except(Root, Excluded, Max_Entries)` prunes every
//!   verification namespace except `Excluded` (Watch/Pipeline/CLI Gate pass
//!   `Generic_Prune_Excluded_Namespaces`) and adds the manifest-based removed
//!   certificate predicate (`Validate::Certificate::Active_Paths` / `Removed`),
//!   the manifest-based removed provenance-shard predicate
//!   (`Provenance::Shard::Active_Names` / `Removed`; empty active manifest is
//!   treated as unknown) and the retired Pipeline stage-checkpoint predicate
//!   (`Build::Pipeline::Maintenance::Retired_Checkpoint_Row::Fn`), so retired `scenario:<ID>`,
//!   certificate, `maintain-provenance-shard` and `maintain-regenerate` stage
//!   rows are evicted while active rows and test-suite slots stay. `Prune` /
//!   `Prune_Except` remain scenario/certificate-agnostic so an ad-hoc CLI
//!   `--Scenario <file>` run keeps its freshly recorded cache row.
//! - `Maintain(Root, Plan, DryRun)`: the one call made by `Test::Impact::Run`
//!   and `Test::Shard::Run` before execution: a non-dry selected plan
//!   invalidates on cross-owner changes and prunes stale/corrupt/excess,
//!   removed test-suite and removed-scenario entries in `maintain-test`
//!   (`Prune_Maintenance`; certificate/shard/regenerate predicates apply in
//!   `Prune_Maintenance_Except` for the other namespaces); `DryRun`,
//!   Full/Release plans (`Mode::Full`), unchanged plans (`Mode::Unchanged`:
//!   empty `Changed`, no suites) and deferred-maintenance scopes (Watch owns
//!   the cycle pass) are no-ops.
//! - `MUST NOT` prune valid unselected suites (`Keep: None`), prune Full/
//!   Release semantics or record a failed outcome; corrupt entries are healed
//!   by eviction and the next run re-records a verified pass.
//!
//! ## Limits
//!
//! - Mechanism-only exception: `Test::Cache` owns only bounded
//!   prune/invalidation predicates and the deferred-maintenance scope depth,
//!   not a measurement or row type; the prune report and ledger rows are
//!   canonical `Validate::Incremental`/`Hosted::Stage::Cache` Containers.
//! - Removed test suites are detected by missing test files for path-named
//!   slots (`ts:`, `vitest:`, `rust-lib:`); removed manifest scenarios are
//!   detected by `Scenario::Cache::Active_Names` (built-ins plus repository
//!   scenario TOML definitions) during `Prune_Maintenance`/`Maintain`.
//!   `rust:<pkg>:<target>` slots and ad-hoc `scenario:<ID>` rows outside the
//!   manifest are pruned by corruption, `Keep`, cross-owner invalidation or the
//!   bounded entry cap.
//! - `Keep` is the complete active slot list for the scanned namespaces when
//!   supplied; `None` prunes only invalid/removed/excess entries.

/// Default bounded verification entry cap (owned by the generic prune).
pub use crate::Validate::Incremental::Maximum_Entries;
/// Verification namespaces owned by the shared outcome cache.
pub use crate::Validate::Incremental::Verification_Namespaces;
/// Cross-owner paths whose changes invalidate verification outcomes.
pub use crate::Validate::Incremental::Cross_Owner_Prefixes;
/// Counts and reclaimed bytes of one bounded cache-prune pass.
pub use crate::Validate::Incremental::Prune_Report;
/// Whether any changed path is a cross-owner metadata/config input.
pub use crate::Validate::Incremental::Cross_Owner_Changed;
/// Evict every verification entry in the namespace of `Stage` (all when
/// empty).
pub use crate::Validate::Incremental::Invalidate_Stage;
/// Invalidate every verification entry when a cross-owner path changed.
pub use crate::Validate::Incremental::Invalidate_Cross_Owner;

fn Removed_Suite_Path(Root: &std::path::Path, Name: &str) -> bool {
	let Path = if let Some(Rest) = Name.strip_prefix("ts:") {
		Rest
	} else if let Some(Rest) = Name.strip_prefix("vitest:") {
		Rest
	} else if let Some(Rest) = Name.strip_prefix("rust-lib:") {
		match Rest.split_once(':') {
			Some((_, Path)) => Path,

			None => return false,
		}
	} else {
		return false;
	};

	!Path.is_empty() && !Root.join(Path).exists()
}

/// Prune stale/corrupt/excess verification entries and collect unreferenced
/// objects through the shared generic owner, adding the removed test-suite
/// dead-row predicate. `Stage` selects one verification namespace
/// (`Maintain.Test` -> `maintain-test`) or every verification namespace when
/// empty.
pub fn Prune(
	Root: &std::path::Path,

	Stage: &str,

	Keep: Option<&[String]>,

	Max_Entries: usize,
) -> Prune_Report {
	let Dead = |Entry: &Hosted::Cache::Entry::Entry| {
		Removed_Suite_Path(Root, &Entry.Name)
	};

	let Dead_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &Dead;

	crate::Validate::Incremental::Prune_With_Dead(
		Root,
		Stage,
		Keep,
		Max_Entries,
		Some(Dead_Ref),
	)
}

/// Prune stale/corrupt/excess `maintain-test` entries with both the removed
/// test-suite path predicate and the manifest-based removed-scenario predicate
/// (`Scenario::Cache::Active_Names`: built-in identifiers plus repository
/// scenario TOML definitions). Non-scenario test-suite slots and active
/// scenario rows are preserved; ad-hoc scenario rows outside the manifest are
/// pruned by this maintenance pass, while `Prune`/`Prune_Except` stay
/// scenario-agnostic so a CLI `--Scenario <file>` run keeps its recorded row.
pub fn Prune_Maintenance(
	Root: &std::path::Path,

	Max_Entries: usize,
) -> Prune_Report {
	let Active = ::Scenario::Cache::Active_Names(Root);

	let Dead = |Entry: &Hosted::Cache::Entry::Entry| {
		Removed_Suite_Path(Root, &Entry.Name)
			|| ::Scenario::Cache::Removed(&Entry.Name, &Active)
	};

	let Dead_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &Dead;

	crate::Validate::Incremental::Prune_With_Dead(
		Root,
		"Maintain.Test",
		None,
		Max_Entries,
		Some(Dead_Ref),
	)
}

/// Prune every verification namespace except `Excluded` with the removed
/// test-suite, manifest-removed-scenario/certificate, retired Pipeline
/// stage-checkpoint and retired provenance-shard dead-row predicates; used by
/// Watch/Pipeline cycles with `Generic_Prune_Excluded_Namespaces` so Gate-owned
/// namespaces stay with `Gate::Incremental::Prune_Owned` and Validate-owned
/// namespaces with `Validate::Prune_Ledger`, and one maintenance pass covers
/// every other verification namespace.
pub fn Prune_Maintenance_Except(
	Root: &std::path::Path,

	Excluded: &[&str],

	Max_Entries: usize,
) -> Prune_Report {
	let Active = ::Scenario::Cache::Active_Names(Root);

	let Active_Certificates = crate::Validate::Certificate::Active_Paths();

	let Active_Shards = crate::Provenance::Shard::Active_Names();

	let Dead = |Entry: &Hosted::Cache::Entry::Entry| {
		Removed_Suite_Path(Root, &Entry.Name)
			|| ::Scenario::Cache::Removed(&Entry.Name, &Active)
			|| (Entry.Namespace == "maintain-validate-certificate"
				&& crate::Validate::Certificate::Removed(
					&Entry.Name,
					&Active_Certificates,
				))
			|| (Entry.Namespace == "maintain-provenance-shard"
				&& crate::Provenance::Shard::Removed(
					&Entry.Name,
					&Active_Shards,
				))
			|| crate::Build::Pipeline::Maintenance::Retired_Checkpoint_Row::Fn(Entry)
	};

	let Dead_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &Dead;

	crate::Validate::Incremental::Prune_With_Dead_Except(
		Root,
		"",
		None,
		Max_Entries,
		Some(Dead_Ref),
		Excluded,
	)
}

/// Prune every verification namespace except `Excluded` with the removed
/// test-suite dead-row predicate; `Gate_Owned_Namespaces` lets Gate-owned
/// namespaces stay with `Gate::Incremental`'s targeted prune.
pub fn Prune_Except(
	Root: &std::path::Path,

	Excluded: &[&str],

	Keep: Option<&[String]>,

	Max_Entries: usize,
) -> Prune_Report {
	let Dead = |Entry: &Hosted::Cache::Entry::Entry| {
		Removed_Suite_Path(Root, &Entry.Name)
	};

	let Dead_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &Dead;

	crate::Validate::Incremental::Prune_With_Dead_Except(
		Root,
		"",
		Keep,
		Max_Entries,
		Some(Dead_Ref),
		Excluded,
	)
}

thread_local! {
	static DEFERRED_MAINTAIN:std::cell::Cell<usize> =
		const { std::cell::Cell::new(0) };
}

/// Scope guard that defers `Maintain` while the caller owns the one pre-run
/// invalidation and post-run prune for its cycle (Watch enters this around
/// `Test::Shard::Run` so `Test::Impact::Run` does not invalidate after fresh
/// outcomes were recorded or prune `maintain-test` a second time).
pub struct Defer_Maintenance_Scope;

impl Defer_Maintenance_Scope {
	/// Enter one deferred-maintenance scope.
	pub fn Enter() -> Self {
		DEFERRED_MAINTAIN.with(|Depth| {
			Depth.set(Depth.get().saturating_add(1));
		});

		Self
	}
}

impl Drop for Defer_Maintenance_Scope {
	fn drop(&mut self) {
		DEFERRED_MAINTAIN.with(|Depth| {
			Depth.set(Depth.get().saturating_sub(1));
		});
	}
}

/// Whether the current thread is inside a deferred-maintenance scope.
pub fn Maintenance_Deferred() -> bool {
	DEFERRED_MAINTAIN.with(|Depth| Depth.get() > 0)
}

/// The one maintenance pass called before test execution: invalidate on
/// cross-owner changes and prune stale/corrupt/excess entries. A
/// deferred-maintenance scope (Watch owns the cycle's single pre-run
/// invalidation, post-run prune and prune snapshot) returns default without
/// touching `Last_Prune`. Every other call clears any prior process-local
/// `Last_Prune` snapshot first (pending invalidation counts stay intact), so a
/// no-op never leaves a previous cycle's report visible; dry runs,
/// Full/Release plans (`Mode::Full`), unchanged plans (`Mode::Unchanged`: no
/// changed files and no selected suites) and active Full/Release bypass scopes
/// are no-ops; a selected non-dry non-bypass plan repopulates the snapshot
/// through `Prune_Maintenance`.
pub fn Maintain(
	Root: &std::path::Path,

	Plan: &crate::Test::Impact::Plan,

	DryRun: bool,
) -> Prune_Report {
	if Maintenance_Deferred() {
		return Prune_Report::default();
	}

	crate::Validate::Incremental::Clear_Last_Prune();

	if crate::Validate::Incremental::Bypass_Active() {
		return Prune_Report::default();
	}

	if DryRun
		|| matches!(
			Plan.Mode,
			crate::Test::Impact::Mode::Full
				| crate::Test::Impact::Mode::Unchanged
		) {
		return Prune_Report::default();
	}

	let _ = Invalidate_Cross_Owner(Root, &Plan.Changed);

	Prune_Maintenance(Root, Maximum_Entries)
}
