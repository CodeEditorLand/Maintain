//! # Provenance::Shard: per-shard Merkle roots and cached shard verification
//!
//! ## Contract
//!
//! - Reuses `Store::Shard` as the single shard taxonomy and
//!   `Store::Shard::Merkle` as the single per-shard Merkle root owner: no
//!   second shard table, root cache or store kind.
//! - `Roots(Root)`: every shard's Merkle root through
//!   `Store::Shard::Merkle::Roots` in `Store::Shard::All` order (empty when the
//!   store file is absent).
//! - `Root_All(Root)`: the whole-store shard Merkle root over the sorted
//!   `shard\troot` rows; deterministic and independent of worker count.
//! - `Verify(Root, Cached) -> Result<Vec<Shard_Result>, String>`: verifies
//!   every shard independently through the one shared verification pass-outcome
//!   owner `Validate::Incremental::Run_Outcome` (Stage
//!   `Maintain.Provenance.Shard`, Name = canonical shard name, namespace
//!   `maintain-provenance-shard`). The identity folds the shard Merkle root,
//!   the canonical shard digest, the sealed manifest digest and the member
//!   count, so an unchanged shard reuses its verified pass outcome without
//!   running the body while any changed row, stale manifest or changed member
//!   set misses and recomputes only that shard. Failed outcomes are never
//!   recorded; `Cached == false` runs every shard body uncached (full/release
//!   verification).
//! - `Verify` returns one `Shard_Result` per shard with the Merkle root, the
//!   canonical shard digest, the sealed manifest digest, member count, cache
//!   status, why-rebuilt reason, pass flag and the typed
//!   `Store::Shard::Verify::Mismatch` problems. Each shard also records one
//!   `Maintain.Provenance.Shard.<Name>` `Hosted::Stage` telemetry row
//!   (cache/why/input/output/success) so metrics show per-shard work.
//! - `All_Problems(Root, Cached)`: the partition problems plus every shard's
//!   problems in the exact order and wording of `Store::Shard::Verify::Fn`;
//!   `All_Problems(Root, false)` is the uncached full-store equivalence of
//!   `Store::Shard::Verify::Fn` while `All_Problems(Root, true)` reuses
//!   unchanged shard outcomes.
//! - `Certificate_Shard_Digest(Roots, Certificate)`: the per-shard Merkle roots
//!   of the shards referenced by a certificate's
//!   `Target/Knowledge.redb#<Section>` input/output rows (through
//!   `Validate::Shard::Of_Section`), folded into one deterministic digest;
//!   certificate check identities include it so a certificate touching an
//!   unchanged shard reuses its verified pass and only certificates touching a
//!   changed shard recompute. `Certificate_Shard_Digest_For(Root, Certificate)`
//!   is the same digest for callers that do not already hold the roots: it
//!   computes only the referenced shards' Merkle roots under one shared read
//!   scope and reuses `Fold_Certificate_Shard_Digest`. Empty when the
//!   certificate references no store section or the store file is absent.
//! - Observability: `Snapshot(Root)` returns the per-shard roots and
//!   whole-store root from one scan; `Roots_JSON`, `Verify_JSON` and
//!   `Report_JSON` project the roots, per-shard verification results, the
//!   shared `Maintain.Provenance.Shard`/`Maintain.Validate.Certificate` ledger
//!   rows and the process-local `Performance::Metrics::Certificate` collector
//!   row for Gate/Validate reports and metrics; an absent store projects empty
//!   roots and an unreadable store adds an additive `error` key with empty
//!   `root_all`/`shards` without dropping the ledger/collector rows
//!   (`Verify_JSON` also keeps empty `root_all`/`shards` beside its `error`).
//!   `Active_Names()`/`Removed(Name, Active)` expose the closed
//!   `Store::Shard::All` manifest for the shared per-shard outcome GC (empty
//!   manifest never marks a row removed).
//! - `MUST NOT` write repository artifacts: the only writes are passing
//!   outcomes in the shared `Hosted::Stage::Cache` verification ledger through
//!   `Validate::Incremental`; failed outcomes are never recorded.
//!
//! ## Limits
//!
//! - Computing the per-shard Merkle roots still reads each member table once
//!   (the root is the proof that a shard is unchanged); the cached outcomes
//!   skip the manifest/partition/certificate verification bodies for unchanged
//!   shards, and one shared read scope answers every member digest.
//! - `Roots`/certificate root digests are additional verification identities;
//!   they are never written into a shard manifest, certificate or artifact, so
//!   sealed manifest and certificate bytes stay byte-identical.

/// Semantic stage id of cached per-shard verification outcomes.
pub const Stage: &str = "Maintain.Provenance.Shard";

/// Schema tag folded into every per-shard verification identity.
pub const Schema: &str = "land.provenance-shard/1";

/// Owner path recorded in per-shard stage telemetry.
pub const Owner_File: &str =
	"Element/Maintain/Configuration/Source/Provenance/Shard.rs";

/// One verified shard result with its Merkle root and cache outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shard_Result {
	/// Canonical `Store::Shard` name.
	pub Shard: String,

	/// Merkle root over the shard's sorted member leaves.
	pub Root: String,

	/// Canonical sealed-digest form of the shard's member pairs
	/// (`Store::Shard::Digest::Fn`).
	pub Digest: String,

	/// Sealed manifest digest, or empty when the manifest is missing.
	pub Manifest_Digest: String,

	/// Number of shard members (families or derived kinds).
	pub Members: usize,

	/// Whether the shard passed verification (or replayed a prior pass).
	pub Passed: bool,

	/// Cache outcome of the per-shard verification body.
	pub Cache: Hosted::Stage::Cache_Status,

	/// Why the body ran or its outcome was reused.
	pub Why: Hosted::Stage::Why_Rebuilt,

	/// Whether this run wrote a pass marker for the shard.
	pub Recorded: bool,

	/// Typed mismatches for this shard; empty on pass or cache hit.
	pub Problems: Vec<Store::Shard::Verify::Mismatch>,
}

impl Shard_Result {
	/// Serialize one shard result for reports and metrics.
	pub fn To_JSON(&self) -> serde_json::Value {
		serde_json::json!({
			"cache": self.Cache.As_Str(),
			"digest": self.Digest,
			"manifest_digest": self.Manifest_Digest,
			"members": self.Members,
			"passed": self.Passed,
			"problems": self
				.Problems
				.iter()
				.map(|Each| {
					serde_json::json!({
						"family": Each.Family,
						"reason": Each.Reason,
						"shard": Each.Shard,
					})
				})
				.collect::<Vec<_>>(),
			"recorded": self.Recorded,
			"root": self.Root,
			"shard": self.Shard,
			"why": self.Why.As_Str(),
		})
	}
}

fn Store_File(Root: &Path) -> PathBuf {
	Root.join(Common::Profile::Layout::Build::StoreFile::Const)
}

/// Every shard's Merkle root in `Store::Shard::All` order; empty when the
/// store file is absent.
pub fn Roots(Root: &Path) -> Result<Vec<(String, String)>, String> {
	let Store = Store_File(Root);

	if !Store.is_file() {
		return Ok(Vec::new());
	}

	Store::Shard::Merkle::Roots(&Store)
}

/// Whole-store shard Merkle root over the sorted `shard\troot` rows; empty
/// when the store file is absent.
pub fn Root_All(Root: &Path) -> Result<String, String> {
	let Roots = Roots(Root)?;

	if Roots.is_empty() {
		return Ok(String::new());
	}

	Ok(Store::Shard::Merkle::Root_All_From_Roots(&Roots))
}

/// Per-shard Merkle roots and the whole-store shard root from one root scan;
/// empty roots and empty store root when the store file is absent.
pub fn Snapshot(
	Root: &Path,
) -> Result<(Vec<(String, String)>, String), String> {
	let Roots = Roots(Root)?;

	if Roots.is_empty() {
		return Ok((Roots, String::new()));
	}

	let Root_All = Store::Shard::Merkle::Root_All_From_Roots(&Roots);

	Ok((Roots, Root_All))
}

/// Report projection of the current per-shard Merkle roots; an unreadable
/// store adds an additive `error` key with empty roots.
pub fn Roots_JSON(Root: &Path) -> serde_json::Value {
	match Snapshot(Root) {
		Ok((Roots, Root_All)) => {
			serde_json::json!({
				"root_all": Root_All,
				"shards": Roots
					.iter()
					.map(|(Shard, Root)| {
						serde_json::json!({ "root": Root, "shard": Shard })
					})
					.collect::<Vec<_>>(),
			})
		},

		Err(Why) => {
			serde_json::json!({
				"error": Why,
				"root_all": "",
				"shards": [],
			})
		},
	}
}

/// Report projection of one per-shard verification run; verifies and records
/// pass outcomes through the shared ledger like `Verify`.
pub fn Verify_JSON(Root: &Path, Cached: bool) -> serde_json::Value {
	match Verify(Root, Cached) {
		Ok(Results) => {
			let Roots: Vec<(String, String)> = Results
				.iter()
				.map(|Each| (Each.Shard.clone(), Each.Root.clone()))
				.collect();

			let Root_All = match Roots.is_empty() {
				true => String::new(),

				false => Store::Shard::Merkle::Root_All_From_Roots(&Roots),
			};

			serde_json::json!({
				"root_all": Root_All,
				"shards": Results
					.iter()
					.map(|Each| Each.To_JSON())
					.collect::<Vec<_>>(),
			})
		},

		Err(Why) => {
			serde_json::json!({
				"error": Why,
				"root_all": "",
				"shards": [],
			})
		},
	}
}

/// One Gate/Validate report projection of shard provenance observability: the
/// current per-shard Merkle roots, the shared `Maintain.Provenance.Shard` and
/// `Maintain.Validate.Certificate` ledger rows, and the process-local
/// certificate outcome cache collector row. An unreadable store adds an
/// additive `error` key while still projecting the ledger and collector rows.
pub fn Report_JSON(Root: &Path) -> serde_json::Value {
	let (Roots, Root_All, Error) = match Snapshot(Root) {
		Ok((Roots, Root_All)) => (Roots, Root_All, None),

		Err(Why) => (Vec::new(), String::new(), Some(Why)),
	};

	let Outcomes = crate::Validate::Incremental::Outcomes(Root);

	let Shard_Outcomes: Vec<serde_json::Value> = Outcomes
		.iter()
		.filter(|Each| Each.Stage == Stage)
		.map(|Each| Each.To_JSON())
		.collect();

	let Certificate_Outcomes: Vec<serde_json::Value> = Outcomes
		.iter()
		.filter(|Each| Each.Stage == crate::Validate::Certificate::Stage)
		.map(|Each| Each.To_JSON())
		.collect();

	let mut Value = serde_json::json!({
		"certificate_cache": crate::Performance::Metrics::Certificate::Snapshot(),
		"certificate_outcomes": Certificate_Outcomes,
		"root_all": Root_All,
		"shard_outcomes": Shard_Outcomes,
		"shards": Roots
			.iter()
			.map(|(Shard, Root)| {
				serde_json::json!({ "root": Root, "shard": Shard })
			})
			.collect::<Vec<_>>(),
	});

	if let Some(Why) = Error {
		Value["error"] = serde_json::json!(Why);
	}

	Value
}

/// Canonical active shard names (`Store::Shard::All` order) for the shared
/// per-shard outcome GC; reuses the closed shard taxonomy, never a second list.
pub fn Active_Names() -> Vec<String> {
	Store::Shard::All::Fn()
		.into_iter()
		.map(|Each| Each.Name().to_string())
		.collect()
}

/// Whether `Name` is a non-empty shard outcome slot absent from `Active`; an
/// empty active manifest is treated as unknown and never reports a row
/// removed.
pub fn Removed(Name: &str, Active: &[String]) -> bool {
	!Name.is_empty()
		&& !Active.is_empty()
		&& !Active.iter().any(|Each| Each == Name)
}

/// Knowledge shards one certificate digest row path references.
pub fn Section_Shards(Path: &str) -> Vec<String> {
	crate::Validate::Shard::Of_Section(Path)
}

/// Per-shard Merkle roots referenced by one certificate's input/output rows,
/// in `Store::Shard::All` order.
pub fn Certificate_Shard_Roots(
	Roots: &[(String, String)],

	Certificate: &Hosted::Derivation::Certificate,
) -> Vec<(String, String)> {
	let mut Wanted: BBTreeSet<String> = BBTreeSet::new();

	for Row in Certificate.Inputs.iter().chain(Certificate.Outputs.iter()) {
		for Shard in Section_Shards(&Row.Path) {
			Wanted.insert(Shard);
		}
	}

	if Wanted.is_empty() {
		return Vec::new();
	}

	Roots.iter().filter(|(Name, _)| Wanted.contains(Name)).cloned().collect()
}

/// Deterministic digest of the per-shard Merkle roots referenced by one
/// certificate; empty when the certificate references no store section.
pub fn Certificate_Shard_Digest(
	Roots: &[(String, String)],

	Certificate: &Hosted::Derivation::Certificate,
) -> String {
	let Selected = Certificate_Shard_Roots(Roots, Certificate);

	Fold_Certificate_Shard_Digest(&Selected)
}

/// Fold selected `(shard, root)` rows into the canonical certificate shard
/// digest; empty for an empty selection.
fn Fold_Certificate_Shard_Digest(Selected: &[(String, String)]) -> String {
	if Selected.is_empty() {
		return String::new();
	}

	let mut Parts: Vec<String> = vec![
		String::from("land.provenance-certificate-shards/1"),
		Schema.to_string(),
	];

	for (Name, Root) in Selected {
		Parts.push(format!("{Name}\t{Root}"));
	}

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	Hosted::Stage::Digest_Parts(&Refs)
}

/// Deterministic digest of the per-shard Merkle roots referenced by one
/// certificate, computing only the referenced shards' roots under one shared
/// read scope; empty when the certificate references no store section or the
/// store file is absent.
pub fn Certificate_Shard_Digest_For(
	Root: &Path,

	Certificate: &Hosted::Derivation::Certificate,
) -> String {
	let mut Wanted: BBTreeSet<String> = BBTreeSet::new();

	for Row in Certificate.Inputs.iter().chain(Certificate.Outputs.iter()) {
		for Shard in Section_Shards(&Row.Path) {
			Wanted.insert(Shard);
		}
	}

	if Wanted.is_empty() {
		return String::new();
	}

	let Store = Store_File(Root);

	if !Store.is_file() {
		return String::new();
	}

	let Ok(_Scope) =
		Store::Foundation::Family::Snapshot::Read_Scope::Enter(&Store)
	else {
		return String::new();
	};

	let mut Selected: Vec<(String, String)> = Vec::new();

	for Shard in Store::Shard::All::Fn() {
		let Name = Shard.Name().to_string();

		if !Wanted.contains(&Name) {
			continue;
		}

		match Store::Shard::Merkle::Root(&Store, Shard) {
			Ok(Root_Digest) => Selected.push((Name, Root_Digest)),

			Err(_) => return String::new(),
		}
	}

	Fold_Certificate_Shard_Digest(&Selected)
}

/// Partition problems: every registered family must resolve to a declared
/// shard; same wording and order as `Store::Shard::Verify::Fn`.
pub fn Partition_Problems() -> Vec<Store::Shard::Verify::Mismatch> {
	let mut Out: Vec<Store::Shard::Verify::Mismatch> = Vec::new();

	for Descriptor in Store::Foundation::Family::All::Fn() {
		if let Err(Why) = Store::Shard::Of::Family(&Descriptor) {
			Out.push(Store::Shard::Verify::Mismatch {
				Shard: String::new(),

				Family: Descriptor.Name(),

				Reason: Why,
			});
		}
	}

	Out
}

/// Partition problems plus every shard result's problems, in the exact order
/// and wording of `Store::Shard::Verify::Fn`.
pub fn Problems(
	Results: &[Shard_Result],
) -> Vec<Store::Shard::Verify::Mismatch> {
	let mut Out = Partition_Problems();

	for Each in Results {
		Out.extend(Each.Problems.iter().cloned());
	}

	Out
}

/// Verify the shard partition and every shard manifest/digest through the
/// shared per-shard outcome ledger; equivalent to `Store::Shard::Verify::Fn`
/// with `Cached == false`.
pub fn All_Problems(
	Root: &Path,

	Cached: bool,
) -> Result<Vec<Store::Shard::Verify::Mismatch>, String> {
	let Results = Verify(Root, Cached)?;

	Ok(Problems(&Results))
}

/// Verify every shard independently through the shared verification outcome
/// ledger; unchanged shards replay their prior pass, changed shards recompute.
pub fn Verify(Root: &Path, Cached: bool) -> Result<Vec<Shard_Result>, String> {
	let Store = Store_File(Root);

	if !Store.is_file() {
		return Ok(Vec::new());
	}

	let _Scope =
		Store::Foundation::Family::Snapshot::Read_Scope::Enter(&Store)?;

	let mut Out: Vec<Shard_Result> =
		Vec::with_capacity(Store::Shard::All::Fn().len());

	for Shard in Store::Shard::All::Fn() {
		let Name = Shard.Name().to_string();

		let Members = Store::Shard::Merkle::Members(&Store, Shard)?;

		let Shard_Root = Store::Shard::Merkle::Root_From_Members(&Members);

		let Digest = Store::Foundation::Family::Set_Digest::Fn(
			&Members,
			|Each| Each.0.as_str(),
			|Each| Each.1.as_str(),
		);

		let Manifest = Store::Shard::Manifest::Read::Fn(&Store, Shard)?;

		let Manifest_Digest = Manifest
			.as_ref()
			.map(|Each| Each.Digest.clone())
			.unwrap_or_default();

		let Member_Count = Store::Shard::Member::Count(Shard);

		let Member_Text = Member_Count.to_string();

		let Input = Hosted::Stage::Digest_Parts(&[
			"land.provenance-shard-input/1",
			Schema,
			Name.as_str(),
			Shard_Root.as_str(),
			Digest.as_str(),
			Manifest_Digest.as_str(),
			Member_Text.as_str(),
		]);

		let Owner = Hosted::Stage::Digest_Parts(&[
			"land.provenance-shard-owner/1",
			Store::Shard::Seal::Schema,
			Common::Profile::Layout::Build::StoreFile::Const,
		]);

		let Generator = Hosted::Stage::Digest_Parts(&[
			"land.provenance-shard-generator/1",
			Schema,
			Store::Shard::Seal::Schema,
			Hosted::Certificate::Digest_Algorithm,
		]);

		let Configuration = crate::Validate::Incremental::Configuration_Digest(
			Stage,
			&Name,
			&[("check", "shard-verify")],
		);

		let Identity = crate::Validate::Incremental::Identity_From_Digests(
			&crate::Validate::Incremental::Namespace_Of(Stage),
			Stage,
			&Name,
			&Input,
			&Owner,
			&Generator,
			&Configuration,
		)
		.ok();

		let ((Verdict, Computed), Measured) = Hosted::Stage::Measure(|| {
			let mut Computed: Vec<Store::Shard::Verify::Mismatch> = Vec::new();

			let Verdict = crate::Validate::Incremental::Run_Outcome(
				Root,
				Stage,
				&Name,
				Identity.as_ref(),
				Cached,
				|| {
					let mut Local: Vec<Store::Shard::Verify::Mismatch> =
						Vec::new();

					if Member_Count == 0 {
						Local.push(Store::Shard::Verify::Mismatch {
							Shard: Name.clone(),

							Family: String::new(),

							Reason: String::from("shard has no families"),
						});
					}

					match &Manifest {
						None => {
							Local.push(Store::Shard::Verify::Mismatch {
								Shard: Name.clone(),

								Family: String::new(),

								Reason: String::from("missing shard manifest"),
							});
						},

						Some(Stored) => {
							if Stored.Shard != Name {
								Local.push(Store::Shard::Verify::Mismatch {
									Shard: Name.clone(),

									Family: String::new(),

									Reason: format!(
										"manifest names shard `{}`",
										Stored.Shard
									),
								});
							}

							if Stored.Families != Member_Count {
								Local.push(Store::Shard::Verify::Mismatch {
									Shard: Name.clone(),

									Family: String::new(),

									Reason: format!(
										"sealed families={} actual={Member_Count}",
										Stored.Families
									),
								});
							}

							if Stored.Digest != Digest {
								Local.push(Store::Shard::Verify::Mismatch {
									Shard: Name.clone(),

									Family: String::new(),

									Reason: format!(
										"sealed={} actual={Digest}",
										Stored.Digest
									),
								});
							}
						},
					}

					Computed = Local.clone();

					match Local.is_empty() {
						true => Ok(()),

						false => {
							Err(Local
								.iter()
								.map(|Each| Each.Reason.clone())
								.collect::<Vec<_>>()
								.join("; "))
						},
					}
				},
			);

			(Verdict, Computed)
		});

		let Passed = Verdict.Result.is_ok();

		let mut Detail = Hosted::Stage::Detail::New(Verdict.Cache, Verdict.Why)
			.With_Success(Passed);

		if let Some(Digest) = &Verdict.Input_Digest {
			Detail = Detail.With_Input(Digest.clone());
		}

		if let Some(Digest) = &Verdict.Output_Digest {
			Detail = Detail.With_Output(Digest.clone());
		}

		::Generator::Stage::Record(
			&format!("Maintain.Provenance.Shard.{Name}"),
			Owner_File,
			Measured,
			Detail,
		);

		Out.push(Shard_Result {
			Shard: Name,

			Root: Shard_Root,

			Digest,

			Manifest_Digest,

			Members: Member_Count,

			Passed,

			Cache: Verdict.Cache,

			Why: Verdict.Why,

			Recorded: Verdict.Recorded,

			Problems: match Passed {
				true => Vec::new(),

				false => Computed,
			},
		});
	}

	Ok(Out)
}

#[cfg(test)]
mod Test {
	use super::{Active_Names, Removed};

	#[test]
	fn Active_Names_And_Removed_Follow_Closed_Shard_Taxonomy() {
		let Active = Active_Names();

		assert_eq!(Active, crate::Validate::Shard::Names());

		assert!(!Active.is_empty(), "shard taxonomy declares active shards");

		assert!(!Removed("Contract", &Active));

		assert!(Removed("Retired", &Active));

		assert!(!Removed("Retired", &[]));

		assert!(!Removed("", &Active));
	}
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
