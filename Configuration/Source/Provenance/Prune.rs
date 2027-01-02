//! # Provenance::Prune: bounded eviction of provenance verification cache rows
//!
//! ## Contract
//!
//! - `Outcomes(Root)`: one bounded `Prune_With_Dead_Except` pass over the
//!   provenance verification namespaces (`maintain-provenance-shard`,
//!   `maintain-provenance-check`, `maintain-provenance-certificate`): active
//!   shard names, the single `check` slot and the registry's certificate
//!   generator IDs are kept, while retired, corrupt and excess rows are evicted
//!   in one collection pass with one `Maintain.Verify.CachePrune` record and one
//!   `Last_Prune` snapshot. Other verification namespaces stay with their
//!   owning callers.
//! - An active Full/Release bypass scope is a no-op: any prior process
//!   snapshot is cleared (pending invalidation counts stay intact) and no row
//!   is pruned.
//!
//! ## Limits
//!
//! - `Outcomes` is a public test seam only: no production caller invokes it
//!   today (two `Test/TestImpact` prune tests drive it); Gate/Validate own
//!   their own bounded prune passes. Kept so those tests pin the bounded
//!   provenance-cache eviction contract without duplicating the pass.
//! - Verification-cache maintenance only; no repository artifact is written.

/// One bounded prune pass over the provenance verification namespaces.
pub fn Outcomes(Root: &Path) -> crate::Validate::Incremental::Prune_Report {
	if crate::Validate::Incremental::Bypass_Active() {
		crate::Validate::Incremental::Clear_Last_Prune();

		return Default::default();
	}

	let Shards = crate::Provenance::Shard::Active_Names();

	let Check_Name = String::from("check");

	let Certificate_Names: Vec<String> = crate::Registry::Ledger::Fn()
		.Generators
		.iter()
		.filter(|Each| !Each.Certificate.is_empty())
		.map(|Each| Each.ID.clone())
		.collect();

	let Certificate_Keep = match Certificate_Names.is_empty() {
		true => None,

		false => Some(Certificate_Names.as_slice()),
	};

	let Shard_Namespace =
		crate::Validate::Incremental::Namespace_For_Stage(crate::Provenance::Shard::Stage);

	let Check_Namespace = crate::Validate::Incremental::Namespace_For_Stage(
		"Maintain.Provenance.Check",
	);

	let Certificate_Namespace =
		crate::Validate::Incremental::Namespace_For_Stage(
			"Maintain.Provenance.Certificate",
		);

	let Extra = |Entry: &Hosted::Cache::Entry::Entry| {
		if Entry.Namespace.as_str() == Shard_Namespace.as_str() {
			return crate::Provenance::Shard::Removed(&Entry.Name, &Shards);
		}

		if Entry.Namespace.as_str() == Check_Namespace.as_str() {
			return Entry.Name != Check_Name;
		}

		if Entry.Namespace.as_str() == Certificate_Namespace.as_str() {
			return Certificate_Keep.is_some_and(|Names| {
				!Names.iter().any(|Each| Each == &Entry.Name)
			});
		}

		false
	};

	let Extra_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &Extra;

	let Excluded: Vec<&str> =
		crate::Validate::Incremental::Verification_Namespaces
			.iter()
			.copied()
			.filter(|Each| {
				!matches!(
					*Each,
					"maintain-provenance-shard"
						| "maintain-provenance-check"
						| "maintain-provenance-certificate"
				)
			})
			.collect();

	crate::Validate::Incremental::Prune_With_Dead_Except(
		Root,
		"",
		None,
		crate::Validate::Incremental::Maximum_Entries,
		Some(Extra_Ref),
		&Excluded,
	)
}

use std::path::Path;