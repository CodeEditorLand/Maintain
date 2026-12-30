//! # Test::Cache: bounded GC, pruning and cross-owner invalidation for test
//! and scenario verification outcome cache entries
//!
//! ## Contract
//!
//! - `Prune(Root, Stage, Keep, Max_Entries) -> Prune_Report`: scans the
//!   shared `Hosted::Stage::Cache` entries in the verification namespace of
//!   `Stage` (`maintain-test` for `Maintain.Test`, or every verification
//!   namespace when `Stage` is empty) and evicts: corrupt/undecodable markers,
//!   markers whose output rows are not a valid `Pass_Output`/`Report_At`
//!   verification row, report-object rows whose content-addressed object is
//!   missing or corrupt, test suite slots (`ts:<path>`, `vitest:<path>`,
//!   `rust-lib:<pkg>:<path>`) whose test file no longer exists, slots not in
//!   `Keep` when `Keep` is supplied, and oldest entries beyond `Max_Entries`
//!   (leases/locked entries are refused and counted as `Failed`). Valid
//!   entries of unselected suites are never pruned when `Keep` is `None`.
//!   After eviction it runs the shared `Hosted::Stage::Cache::Collect` sweep
//!   for unreferenced objects and returns scanned/kept/pruned/corrupt/failed
//!   counts and reclaimed bytes; a `Maintain.Test.CachePrune` stage record
//!   reports the pass to `Performance::Metrics`.
//! - `Invalidate_Stage(Root, Stage) -> usize`: evicts every verification
//!   entry in the namespace of `Stage` (all verification namespaces when
//!   empty), returning the number removed, then collects unreferenced
//!   objects.
//! - `Cross_Owner_Changed(Changed) -> bool` /
//!   `Invalidate_Cross_Owner(Root, Changed) -> usize`: Registry, Ownership,
//!   WorkspaceTopology, Template, Configuration, workspace/package config and
//!   `.config/land` changes invalidate all verification outcome entries so no
//!   stale pass survives a cross-owner metadata change; unrelated paths
//!   return zero and leave the cache intact.
//! - `Maintain(Root, Plan, DryRun)`: the one call made by `Test::Impact::Run`
//!   and `Test::Shard::Run` before execution: a non-dry plan invalidates on
//!   cross-owner changes and prunes stale/corrupt/excess entries.
//! - `MUST NOT` prune valid unselected suites, prune Full/Release semantics or
//!   record a failed outcome; corrupt entries are healed by eviction and the
//!   next run re-records a verified pass.
//!
//! ## Limits
//!
//! - Removed test suites are detected by missing test files for path-named
//!   slots (`ts:`, `vitest:`, `rust-lib:`); `rust:<pkg>:<target>` and
//!   `scenario:<ID>` slots are pruned by corruption, `Keep`, cross-owner
//!   invalidation or the bounded entry cap rather than by manifest scanning.
//! - `Keep` is the complete active slot list for the scanned namespaces when
//!   supplied; `None` prunes only invalid/removed/excess entries.

/// Verification namespaces owned by the shared outcome cache.
pub const Verification_Namespaces:&[&str] = &[
	"maintain-test",
	"maintain-validate",
	"maintain-gate",
	"maintain-regenerate",
	"maintain-provenance",
	"maintain-typescript-validity",
	"maintain-verification",
];

/// Default bounded verification entry cap.
pub const Maximum_Entries:usize = 4096;

/// Source owner path recorded in cache-prune stage telemetry.
pub const Owner:&str = "Element/Maintain/Configuration/Source/Test/Cache.rs";

/// Cross-owner paths whose changes invalidate verification outcomes.
pub const Cross_Owner_Prefixes:&[&str] = &[
	"Element/Maintain/Configuration/Source/Registry.rs",
	"Element/Maintain/Generator/Source/Registry.rs",
	"Element/Maintain/Configuration/Source/Ownership",
	"Element/Maintain/Configuration/Source/Build/Resolution/WorkspaceTopology",
	"Element/Maintain/Configuration/Source/Build/Resolution",
	"Element/Maintain/Configuration/Source/Template",
	"Element/Maintain/Configuration/Source/Template.rs",
	"Element/Maintain/Configuration/Source/Configuration",
	"Element/Maintain/Configuration/Source/Validate/Registry.rs",
	"Element/Maintain/Cargo.toml",
	"Cargo.toml",
	".config/land",
];

/// Counts and reclaimed bytes of one bounded cache-prune pass.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Prune_Report {
	/// Verification entries inspected.
	pub Scanned:u64,

	/// Valid verification entries kept.
	pub Kept:u64,

	/// Valid but stale entries evicted (removed suite, `Keep`, bounded cap).
	pub Pruned:u64,

	/// Corrupt/invalid markers or missing/corrupt report objects evicted.
	pub Corrupt:u64,

	/// Evictions refused by leases/locks or filesystem failures.
	pub Failed:u64,

	/// Cache bytes reclaimed by the shared object sweep.
	pub Reclaimed_Bytes:u64,
}

impl Prune_Report {
	/// One-line deterministic summary.
	pub fn Summary(&self) -> String {
		format!(
			"cache-prune scanned={} kept={} pruned={} corrupt={} failed={} reclaimed-bytes={}",
			self.Scanned,
			self.Kept,
			self.Pruned,
			self.Corrupt,
			self.Failed,
			self.Reclaimed_Bytes
		)
	}

	/// Serialized prune report.
	pub fn To_JSON(&self) -> serde_json::Value {
		serde_json::json!({
			"corrupt": self.Corrupt,
			"failed": self.Failed,
			"kept": self.Kept,
			"pruned": self.Pruned,
			"reclaimed_bytes": self.Reclaimed_Bytes,
			"scanned": self.Scanned,
			"schema": "Land.TestCachePrune/1",
		})
	}
}

fn Namespaces_For(Stage:&str) -> Vec<String> {
	if Stage.is_empty() {
		Verification_Namespaces.iter().map(|Each| Each.to_string()).collect()
	} else {
		vec![crate::Validate::Incremental::Namespace_Of(Stage)]
	}
}

fn Normalize_Path(Text:&str) -> String {
	let mut Out = Text.trim().replace('\\', "/");

	while Out.starts_with("./") {
		Out = Out[2..].to_string();
	}

	Out
}

/// Whether any changed path is a cross-owner metadata/config input whose
/// change invalidates all verification outcome cache entries.
pub fn Cross_Owner_Changed(Changed:&[String]) -> bool {
	Changed.iter().any(|Each| {
		let File = Normalize_Path(Each);

		Cross_Owner_Prefixes.iter().any(|Prefix| {
			File == *Prefix
				|| File.starts_with(&format!("{Prefix}/"))
				|| Prefix.starts_with(&format!("{File}/"))
		})
	})
}

fn Matches_Verification(Marker:&Hosted::Stage::Cache::Marker, Name:&str) -> bool {
	if Marker.Schema != Hosted::Stage::Cache::Schema {
		return false;
	}

	let Outputs_Valid = !Marker.Outputs.is_empty()
		&& Marker.Output_Digest
			== Hosted::Stage::Cache::Digest_Outputs(&Marker.Outputs);

	let Expected = crate::Validate::Incremental::Pass_Output(&Marker.Stage, Name);

	let Pass_Outcome = Marker.Outputs.len() == 1
		&& Marker.Outputs[0].At == Expected.At
		&& Marker.Outputs[0].Digest == Expected.Digest;

	let Report = Marker.Outputs.len() == 1
		&& Marker.Outputs[0].At
			== crate::Validate::Incremental::Report_At(&Marker.Stage, Name)
		&& !Marker.Outputs[0].Digest.is_empty();

	Outputs_Valid && (Pass_Outcome || Report)
}

fn Evict_Entry(
	Manager:&Hosted::Cache::Manager::Manager,

	Entry:&Hosted::Cache::Entry::Entry,
) -> bool {
	let Ok(Key) = Hosted::Cache::Key::Key::Of(
		&Entry.Namespace,
		&Entry.Name,
		&Entry.Producer,
		&Entry.Source,
	) else {
		return false;
	};

	matches!(Manager.Evict(&Key), Hosted::Cache::Manager::Evict::Removed)
}

fn Removed_Suite_Path(Root:&std::path::Path, Name:&str) -> bool {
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
/// objects. `Stage` selects one verification namespace (`Maintain.Test` ->
/// `maintain-test`) or every verification namespace when empty.
pub fn Prune(
	Root:&std::path::Path,

	Stage:&str,

	Keep:Option<&[String]>,

	Max_Entries:usize,
) -> Prune_Report {
	let (Report, Measured) = Hosted::Stage::Measure(|| {
		let Manager = Hosted::Stage::Cache::Manager_Of(Root);

		let Before = Manager.Stats();

		let Namespaces = Namespaces_For(Stage);

		let mut Report = Prune_Report::default();

		let mut Kept_Rows:Vec<(u64, String)> = Vec::new();

		for Entry in Manager.Entries() {
			if !Namespaces.iter().any(|Each| Each == &Entry.Namespace) {
				continue;
			}

			Report.Scanned += 1;

			let Marker = serde_json::from_value::<Hosted::Stage::Cache::Marker>(
				Entry.Payload.clone(),
			)
			.ok();

			let Some(Marker) = Marker else {
				Report.Corrupt += 1;

				if !Evict_Entry(&Manager, &Entry) {
					Report.Failed += 1;
				}

				continue;
			};

			if !Matches_Verification(&Marker, &Entry.Name) {
				Report.Corrupt += 1;

				if !Evict_Entry(&Manager, &Entry) {
					Report.Failed += 1;
				}

				continue;
			}

			let Report_Object_Missing = Marker
				.Outputs
				.iter()
				.find(|Each| {
					Each.At
						== crate::Validate::Incremental::Report_At(
							&Marker.Stage,
							&Entry.Name,
						)
				})
				.is_some_and(|Each| {
					Hosted::Stage::Cache::Read_Object(&Manager, &Each.Digest)
						.is_none()
				});

			if Report_Object_Missing {
				Report.Corrupt += 1;

				if !Evict_Entry(&Manager, &Entry) {
					Report.Failed += 1;
				}

				continue;
			}

			if Removed_Suite_Path(Root, &Entry.Name) {
				Report.Pruned += 1;

				if !Evict_Entry(&Manager, &Entry) {
					Report.Failed += 1;
				}

				continue;
			}

			if let Some(Keep) = Keep {
				if !Keep.iter().any(|Each| Each == &Entry.Name) {
					Report.Pruned += 1;

					if !Evict_Entry(&Manager, &Entry) {
						Report.Failed += 1;
					}

					continue;
				}
			}

			Kept_Rows.push((Entry.Updated, Entry.Name.clone()));
		}

		if Max_Entries > 0 && Kept_Rows.len() > Max_Entries {
			Kept_Rows.sort_by(|Left, Right| {
				Left.0.cmp(&Right.0).then_with(|| Left.1.cmp(&Right.1))
			});

			let Excess = Kept_Rows.len() - Max_Entries;

			let Evict_Names:Vec<String> = Kept_Rows
				.iter()
				.take(Excess)
				.map(|(_, Name)| Name.clone())
				.collect();

			for Entry in Manager.Entries() {
				if !Evict_Names.iter().any(|Each| Each == &Entry.Name) {
					continue;
				}

				if Evict_Entry(&Manager, &Entry) {
					Report.Pruned += 1;
				} else {
					Report.Failed += 1;
				}
			}
		}

		Report.Kept = Manager
			.Entries()
			.iter()
			.filter(|Each| Namespaces.iter().any(|Name| Name == &Each.Namespace))
			.filter(|Each| {
				serde_json::from_value::<Hosted::Stage::Cache::Marker>(
					Each.Payload.clone(),
				)
				.ok()
				.is_some_and(|Marker| Matches_Verification(&Marker, &Each.Name))
			})
			.count() as u64;

		let After = Hosted::Stage::Cache::Collect(&Manager, None);

		Report.Reclaimed_Bytes = Before.Bytes.saturating_sub(After.Bytes);

		Report
	});

	let mut Detail = Hosted::Stage::Detail::New(
		Hosted::Stage::Cache_Status::Uncached,
		Hosted::Stage::Why_Rebuilt::Always_Run,
	)
	.With_Success(Report.Failed == 0)
	.With_Changed(Report.Pruned > 0 || Report.Corrupt > 0);

	let Scanned = Report.Scanned.to_string();

	let Kept = Report.Kept.to_string();

	let Pruned = Report.Pruned.to_string();

	let Corrupt = Report.Corrupt.to_string();

	let Failed = Report.Failed.to_string();

	let Output = Hosted::Stage::Digest_Parts(&[
		"land.test-cache-prune/1",
		Scanned.as_str(),
		Kept.as_str(),
		Pruned.as_str(),
		Corrupt.as_str(),
		Failed.as_str(),
	]);

	Detail = Detail.With_Output(Output.as_str());

	::Generator::Stage::Record("Maintain.Test.CachePrune", Owner, Measured, Detail);

	Report
}

/// Evict every verification entry in the namespace of `Stage` (all
/// verification namespaces when `Stage` is empty).
pub fn Invalidate_Stage(Root:&std::path::Path, Stage:&str) -> usize {
	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Namespaces = Namespaces_For(Stage);

	let mut Removed = 0usize;

	for Entry in Manager.Entries() {
		if !Namespaces.iter().any(|Each| Each == &Entry.Namespace) {
			continue;
		}

		if Evict_Entry(&Manager, &Entry) {
			Removed += 1;
		}
	}

	let _ = Hosted::Stage::Cache::Collect(&Manager, None);

	Removed
}

/// Invalidate every verification outcome entry when a cross-owner metadata
/// or config path changed; unrelated changes return zero.
pub fn Invalidate_Cross_Owner(Root:&std::path::Path, Changed:&[String]) -> usize {
	if !Cross_Owner_Changed(Changed) {
		return 0;
	}

	Invalidate_Stage(Root, "")
}

/// The one maintenance pass called before test execution: invalidate on
/// cross-owner changes and prune stale/corrupt/excess entries (non-dry only).
pub fn Maintain(
	Root:&std::path::Path,

	Plan:&crate::Test::Impact::Plan,

	DryRun:bool,
) -> Prune_Report {
	if DryRun {
		return Prune_Report::default();
	}

	let _ = Invalidate_Cross_Owner(Root, &Plan.Changed);

	Prune(Root, "Maintain.Test", None, Maximum_Entries)
}
