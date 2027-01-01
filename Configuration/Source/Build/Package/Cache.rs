//! # Build::Package::Cache: bounded GC, cross-owner invalidation and corruption recovery for package stage-cache entries
//!
//! ## Contract
//!
//! - `Copy_Namespace` / `Stage_Namespace` / `Namespaces`: the two
//!   `Hosted::Stage::Cache` namespaces owned by the package stage
//!   (`maintain-package-copy` for `Maintain.Package.Copy` and
//!   `maintain-package-stage` for `Maintain.Package.Stage`). No second cache,
//!   root, manager or policy is created; every pass uses
//!   `Hosted::Stage::Cache::Manager_Of` and
//!   `Hosted::Stage::Cache::Collect_With_Dead` (guarded `Manager::Evict`,
//!   leases respected, shared object/tree sweep).
//! - `Cross_Owner_Prefixes` / `Cross_Owner_Changed(Changed) -> bool`: the
//!   product (`Element/Sky/Public/product.json`), profile/plan/configuration
//!   (`Build/Resolution`, `Configuration`, `.config/land`), package
//!   source/generator (`Build/Package`, `Build/Contract`,
//!   `Element/Mountain/Cargo.toml`, `Element/SideCar/Cache.json`) and output
//!   (`built`) paths whose changes invalidate every package cache entry;
//!   unrelated paths return false.
//! - `Prune(Root, Keep, Max_Entries)` / `Prune_With_Dead(.., Extra)`: one
//!   bounded collection pass over the package namespaces: corrupt/undecodable
//!   or shape-invalid markers (schema/output-digest/stage/output-shape
//!   mismatch), markers whose referenced object is corrupt, markers outside
//!   `Keep` (active package roots), markers whose package output root is gone
//!   or whose `BUILD.json`/`SHA256SUMS.txt` bytes no longer match their
//!   recorded digests, owner-supplied `Extra` dead rows and oldest entries over
//!   `Max_Entries` (`0` = no cap) are evicted; valid unselected markers are
//!   kept. Corrupt envelope files are removed by the shared manager collection
//!   and counted. Returns `Prune_Report` and emits one
//!   `Maintain.Package.CachePrune` stage record. Inside
//!   `Validate::Incremental::Bypass_Scope` (`Bypass_Active`) both are no-ops:
//!   they clear only the process-local last-prune snapshot (pending
//!   invalidation counts stay intact) and return the default report without
//!   scanning, evicting or emitting a stage record, mirroring
//!   `Validate::Incremental::Prune`.
//! - `Invalidate(Root)` evicts every package cache entry;
//!   `Invalidate_Cross_Owner(Root, Changed)` does so only when
//!   `Cross_Owner_Changed(Changed)`; `Maintain(Root, Changed, DryRun)` is the
//!   one maintenance entry point (cross-owner invalidation followed by bounded
//!   prune, no-op on `DryRun`). Inside `Validate::Incremental::Bypass_Scope`
//!   (`Bypass_Active`) all three are no-ops: they clear only the process-local
//!   last-prune snapshot (pending invalidation counts stay intact) and return
//!   zero/default without removing entries, mirroring `Validate::Incremental`.
//! - `Prune_Report::Invalidated` carries the package entries evicted by
//!   `Invalidate`/`Invalidate_Cross_Owner` since the previous prune pass;
//!   `Last_Prune()` / `Last_Invalidated()` expose the process-local snapshot
//!   for `Performance::Metrics` (`Package_Prune` row, `package-prune` JSONL
//!   kind, `package.prune-*` budgets), `Clear_Last_Prune()` clears only the
//!   last-prune snapshot (leaving pending invalidation counts intact) so a
//!   caller such as `Build::Watch` can tell whether its own cycle produced a
//!   fresh prune report, and `Reset_Prune_State()` clears both for test
//!   isolation. No second cache or store is created.
//! - `MUST` preserve `BUILD.json`/`SHA256SUMS.txt` reuse, `Verify`/`Probe`/
//!   `Ledger` semantics and atomic swap; GC only evicts cache entries/objects,
//!   never package outputs. The next stage after eviction/prune records fresh
//!   verified markers deterministically.
//!
//! ## Limits
//!
//! - Copy-marker output trees are local-verified by `Build::Package::Digest`
//!   (absolute `app/` path, not object-stored), so `Prune` validates their
//!   shape and existence rather than re-hashing the whole `app/` tree;
//!   full-stage manifest/checksum bytes are small and are re-hashed.
//! - Process-wide cache limits and object sweeping remain owned by
//!   `Hosted::Cache`; this module supplies only the package dead-entry
//!   predicate, `Keep`/cap ordering and package telemetry.

/// Cache namespace of the package copy stage (`Maintain.Package.Copy`).
pub const Copy_Namespace: &str = "maintain-package-copy";

/// Cache namespace of the full package stage (`Maintain.Package.Stage`).
pub const Stage_Namespace: &str = "maintain-package-stage";

/// Every cache namespace owned by the package stage.
pub const Namespaces: &[&str] = &[Copy_Namespace, Stage_Namespace];

/// Default bounded package cache entry cap used by prune/maintain callers.
pub const Maximum_Entries: usize = 256;

/// Cross-owner paths whose changes invalidate every package cache entry.
pub const Cross_Owner_Prefixes: &[&str] = &[
	"Element/Sky/Public/product.json",
	"Element/Maintain/Configuration/Source/Build/Resolution",
	"Element/Maintain/Configuration/Source/Build/Resolution.rs",
	"Element/Maintain/Configuration/Source/Build/Package",
	"Element/Maintain/Configuration/Source/Build/Contract",
	"Element/Maintain/Configuration/Source/Configuration",
	"Element/Maintain/Configuration/Source/Configuration.rs",
	"Element/Maintain/ConfigurationCore/Source",
	"Element/Maintain/ConfigurationCore/Cargo.toml",
	"Element/Maintain/BuildTarget/Source",
	"Element/Maintain/BuildTarget/Cargo.toml",
	"Element/Mountain/Cargo.toml",
	"Element/SideCar/Cache.json",
	".config/land",
	"built",
];

/// Counts and reclaimed bytes of one bounded package-cache prune pass.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Prune_Report {
	/// Package cache entries inspected (payload-corrupt entries included).
	pub Scanned: u64,

	/// Valid package cache entries kept.
	pub Kept: u64,

	/// Valid stale entries selected for eviction (Keep, Extra, stale output,
	/// cap).
	pub Pruned: u64,

	/// Corrupt/invalid markers or envelope files removed.
	pub Corrupt: u64,

	/// Intended evictions refused by leases, locks or filesystem failures.
	pub Failed: u64,

	/// Unreferenced content objects and directory manifests swept by the pass.
	pub Objects_Removed: u64,

	/// Cache entry bytes reclaimed by the pass.
	pub Reclaimed_Bytes: u64,

	/// Cross-owner invalidation entries evicted since the previous prune pass.
	#[serde(default)]
	pub Invalidated: u64,
}

impl Prune_Report {
	/// One-line deterministic summary.
	pub fn Summary(&self) -> String {
		format!(
			"package-cache-prune scanned={} kept={} pruned={} corrupt={} failed={} objects-removed={} reclaimed-bytes={} invalidated={}",
			self.Scanned,
			self.Kept,
			self.Pruned,
			self.Corrupt,
			self.Failed,
			self.Objects_Removed,
			self.Reclaimed_Bytes,
			self.Invalidated
		)
	}

	/// Serialized prune report.
	pub fn To_JSON(&self) -> serde_json::Value {
		serde_json::json!({
			"corrupt": self.Corrupt,
			"failed": self.Failed,
			"invalidated": self.Invalidated,
			"kept": self.Kept,
			"objects_removed": self.Objects_Removed,
			"pruned": self.Pruned,
			"reclaimed_bytes": self.Reclaimed_Bytes,
			"scanned": self.Scanned,
			"schema": "Land.PackageCachePrune/1",
		})
	}
}

static PENDING_INVALIDATED: std::sync::atomic::AtomicU64 =
	std::sync::atomic::AtomicU64::new(0);

static LAST_PRUNE: std::sync::Mutex<Option<Prune_Report>> =
	std::sync::Mutex::new(None);

fn Normalize_Changed(Text: &str) -> String {
	let mut Out = Hosted::Path::Slash::Fn(Text.trim());

	while Out.starts_with("./") {
		Out = Out[2..].to_string();
	}

	Out
}

/// Whether any changed path is a package profile/config/product/source/output
/// cross-owner input whose change invalidates every package cache entry.
pub fn Cross_Owner_Changed(Changed: &[String]) -> bool {
	Changed.iter().any(|Each| {
		let File = Normalize_Changed(Each);

		!File.is_empty()
			&& Cross_Owner_Prefixes.iter().any(|Prefix| {
				File == *Prefix
					|| File.starts_with(&format!("{Prefix}/"))
					|| Prefix.starts_with(&format!("{File}/"))
			})
	})
}

fn Is_Package_Namespace(Namespace: &str) -> bool {
	Namespaces.iter().any(|Each| *Each == Namespace)
}

fn Normalize_Path(Root: &Path, Text: &str) -> String {
	let mut Raw = Hosted::Path::Slash::Fn(Text.trim());

	while Raw.starts_with("./") {
		Raw = Raw[2..].to_string();
	}

	let Path = Path::new(&Raw);

	let Absolute = match Path.is_absolute() {
		true => Path.to_path_buf(),

		false => Root.join(Path),
	};

	let Canonical = std::fs::canonicalize(&Absolute).unwrap_or(Absolute);

	Hosted::Path::Slash::Fn(&Canonical.to_string_lossy())
}

/// Validated package marker shape with its package root and output paths.
enum Shape {
	Copy {
		Package_Root: PathBuf,
		App: PathBuf,
	},

	Stage {
		Package_Root: PathBuf,

		App: PathBuf,

		Manifest: PathBuf,

		Sums: PathBuf,

		Manifest_Digest: String,

		Sums_Digest: String,
	},
}

impl Shape {
	fn Package_Root(&self) -> &Path {
		match self {
			Shape::Copy { Package_Root, .. } => Package_Root,

			Shape::Stage { Package_Root, .. } => Package_Root,
		}
	}

	fn Stale(&self) -> bool {
		match self {
			Shape::Copy { App, .. } => !App.is_dir(),

			Shape::Stage {
				App,

				Manifest,

				Sums,

				Manifest_Digest,

				Sums_Digest,
				..
			} => {
				if !App.is_dir() || !Manifest.is_file() || !Sums.is_file() {
					return true;
				}

				let Manifest_Ok = Hosted::Digest::Stream::Read(Manifest)
					.map(|(Digest, _)| Digest == Manifest_Digest.as_str())
					.unwrap_or(false);

				let Sums_Ok = Hosted::Digest::Stream::Read(Sums)
					.map(|(Digest, _)| Digest == Sums_Digest.as_str())
					.unwrap_or(false);

				!Manifest_Ok || !Sums_Ok
			},
		}
	}
}

fn Marker_Shape(
	Namespace: &str,

	Marker: &Hosted::Stage::Cache::Marker,
) -> Option<Shape> {
	if Marker.Generator.is_empty()
		|| Marker.Input_Digest.is_empty()
		|| Marker.Configuration_Digest.is_empty()
	{
		return None;
	}

	if Marker
		.Outputs
		.iter()
		.any(|Each| !Hosted::Digest::Is_Canonical::Fn(&Each.Digest))
	{
		return None;
	}

	match Namespace {
		Copy_Namespace => {
			if Marker.Stage != "Maintain.Package.Copy"
				|| Marker.Outputs.len() != 1
			{
				return None;
			}

			let App = PathBuf::from(&Marker.Outputs[0].At);

			if App.file_name().and_then(|Each| Each.to_str()) != Some("app") {
				return None;
			}

			let Package_Root = App.parent()?.to_path_buf();

			if Package_Root.as_os_str().is_empty() {
				return None;
			}

			Some(Shape::Copy { Package_Root, App })
		},

		Stage_Namespace => {
			if Marker.Stage != "Maintain.Package.Stage"
				|| Marker.Outputs.len() != 3
			{
				return None;
			}

			let mut Manifest: Option<(PathBuf, String)> = None;

			let mut Sums: Option<(PathBuf, String)> = None;

			let mut App: Option<PathBuf> = None;

			for Each in &Marker.Outputs {
				let At = PathBuf::from(&Each.At);

				match At.file_name().and_then(|Each| Each.to_str()) {
					Some("BUILD.json") => {
						if Manifest.is_some() {
							return None;
						}

						Manifest = Some((At, Each.Digest.clone()));
					},

					Some("SHA256SUMS.txt") => {
						if Sums.is_some() {
							return None;
						}

						Sums = Some((At, Each.Digest.clone()));
					},

					Some("app") => {
						if App.is_some() {
							return None;
						}

						App = Some(At);
					},

					_ => return None,
				}
			}

			let (Manifest, Manifest_Digest) = Manifest?;

			let (Sums, Sums_Digest) = Sums?;

			let App = App?;

			let Package_Root = Manifest.parent()?.to_path_buf();

			if Package_Root.as_os_str().is_empty()
				|| Sums.parent() != Some(Package_Root.as_path())
			{
				return None;
			}

			let Expected_App = Package_Root.join("app");

			if Hosted::Path::Slash::Fn(&Expected_App.to_string_lossy())
				!= Hosted::Path::Slash::Fn(&App.to_string_lossy())
			{
				return None;
			}

			Some(Shape::Stage {
				Package_Root,
				App,
				Manifest,
				Sums,
				Manifest_Digest,
				Sums_Digest,
			})
		},

		_ => None,
	}
}

fn Has_Corrupt_Object(
	Manager: &Hosted::Cache::Manager::Manager,

	Marker: &Hosted::Stage::Cache::Marker,
) -> bool {
	for Each in &Marker.Outputs {
		let Some(Path) =
			Hosted::Stage::Cache::Object_Path(Manager, &Each.Digest)
		else {
			continue;
		};

		if Path.is_file()
			&& Hosted::Stage::Cache::Read_Object(Manager, &Each.Digest)
				.is_none()
		{
			return true;
		}
	}

	false
}

/// Bounded GC/pruning of stale, corrupt and excess package stage-cache entries.
/// An active Full/Release bypass scope clears only the process-local
/// `Last_Prune` snapshot (pending invalidation counts stay intact) and returns
/// the default report without scanning or evicting entries.
pub fn Prune(
	Root: &Path,

	Keep: Option<&[String]>,

	Max_Entries: usize,
) -> Prune_Report {
	Prune_With_Dead(Root, Keep, Max_Entries, None)
}

/// `Prune` with an owner-supplied dead-entry predicate for package entries.
/// An active Full/Release bypass scope clears only the process-local
/// `Last_Prune` snapshot (pending invalidation counts stay intact) and returns
/// the default report without scanning or evicting entries.
pub fn Prune_With_Dead(
	Root: &Path,

	Keep: Option<&[String]>,

	Max_Entries: usize,

	Extra: Option<&dyn Fn(&Hosted::Cache::Entry::Entry) -> bool>,
) -> Prune_Report {
	if crate::Validate::Incremental::Bypass_Active() {
		Clear_Last_Prune();

		return Prune_Report::default();
	}

	let (Report, Measured) = Hosted::Stage::Measure(|| {
		let Manager = Hosted::Stage::Cache::Manager_Of(Root);

		let Before = Manager.Stats();

		let Active: Option<BBTreeSet<String>> = Keep.map(|Paths| {
			Paths.iter().map(|Each| Normalize_Path(Root, Each)).collect()
		});

		let mut Scanned = 0u64;

		let mut Pruned = 0u64;

		let mut Corrupt = 0u64;

		let mut Victims: BBTreeSet<(String, String, String, String)> =
			BBTreeSet::new();

		let mut Survivors: Vec<(u64, String, String, String, String)> =
			Vec::new();

		for Entry in Manager.Entries() {
			if !Is_Package_Namespace(&Entry.Namespace) {
				continue;
			}

			let Identity = (
				Entry.Namespace.clone(),
				Entry.Name.clone(),
				Entry.Producer.clone(),
				Entry.Source.clone(),
			);

			let Decoded = serde_json::from_value::<Hosted::Stage::Cache::Marker>(
				Entry.Payload.clone(),
			);

			let Marker = match Decoded {
				Ok(Marker)
					if Marker.Schema == Hosted::Stage::Cache::Schema
						&& !Marker.Outputs.is_empty()
						&& Marker.Output_Digest
							== Hosted::Stage::Cache::Digest_Outputs(
								&Marker.Outputs,
							) =>
				{
					Marker
				},

				_ => {
					Scanned += 1;

					Corrupt += 1;

					Victims.insert(Identity);

					continue;
				},
			};

			let Some(Shape) = Marker_Shape(&Entry.Namespace, &Marker) else {
				Scanned += 1;

				Corrupt += 1;

				Victims.insert(Identity);

				continue;
			};

			Scanned += 1;

			if Has_Corrupt_Object(&Manager, &Marker) {
				Corrupt += 1;

				Victims.insert(Identity);

				continue;
			}

			if Extra.is_some_and(|Predicate| Predicate(&Entry)) {
				Pruned += 1;

				Victims.insert(Identity);

				continue;
			}

			let Package_Root =
				Normalize_Path(Root, &Shape.Package_Root().to_string_lossy());

			if let Some(Active) = &Active {
				if !Active.contains(&Package_Root) {
					Pruned += 1;

					Victims.insert(Identity);

					continue;
				}
			}

			if Shape.Stale() {
				Pruned += 1;

				Victims.insert(Identity);

				continue;
			}

			Survivors.push((
				Entry.Updated,
				Entry.Namespace.clone(),
				Entry.Name.clone(),
				Entry.Producer.clone(),
				Entry.Source.clone(),
			));
		}

		if Max_Entries > 0 && Survivors.len() > Max_Entries {
			Survivors.sort();

			let Excess = Survivors.len() - Max_Entries;

			for (_, Namespace, Name, Producer, Source) in
				Survivors.into_iter().take(Excess)
			{
				Pruned += 1;

				Victims.insert((Namespace, Name, Producer, Source));
			}
		}

		let Dead = |Entry: &Hosted::Cache::Entry::Entry| {
			Victims.contains(&(
				Entry.Namespace.clone(),
				Entry.Name.clone(),
				Entry.Producer.clone(),
				Entry.Source.clone(),
			))
		};

		let Collected =
			Hosted::Stage::Cache::Collect_With_Dead(&Manager, None, &Dead);

		let Failed = (Pruned + Corrupt).saturating_sub(Collected.Dead);

		let Corrupt = Corrupt + Collected.Corrupt_Removed;

		let Kept = Scanned
			.saturating_sub(Pruned + (Corrupt - Collected.Corrupt_Removed));

		let Reclaimed_Bytes =
			Before.Bytes.saturating_sub(Collected.Snapshot.Bytes);

		let Invalidated =
			PENDING_INVALIDATED.swap(0, std::sync::atomic::Ordering::Relaxed);

		Prune_Report {
			Scanned,
			Kept,
			Pruned,
			Corrupt,
			Failed,
			Objects_Removed: Collected.Objects_Removed,
			Reclaimed_Bytes,
			Invalidated,
		}
	});

	if let Ok(mut Guard) = LAST_PRUNE.lock() {
		*Guard = Some(Report.clone());
	}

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
		"land.package-cache-prune/1",
		Scanned.as_str(),
		Kept.as_str(),
		Pruned.as_str(),
		Corrupt.as_str(),
		Failed.as_str(),
	]);

	Detail = Detail.With_Output(Output.as_str());

	::Generator::Stage::Record(
		"Maintain.Package.CachePrune",
		"Element/Maintain/Configuration/Source/Build/Package/Cache.rs",
		Measured,
		Detail,
	);

	Report
}

/// Evict every package stage-cache entry (copy and full stage) and sweep
/// unreferenced package objects through the shared collection owner. An active
/// Full/Release bypass scope clears only the process-local `Last_Prune`
/// snapshot (pending invalidation counts stay intact) and returns 0 without
/// removing entries.
pub fn Invalidate(Root: &Path) -> usize {
	if crate::Validate::Incremental::Bypass_Active() {
		Clear_Last_Prune();

		return 0;
	}

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Dead = |Entry: &Hosted::Cache::Entry::Entry| {
		Is_Package_Namespace(&Entry.Namespace)
	};

	let Removed =
		Hosted::Stage::Cache::Collect_With_Dead(&Manager, None, &Dead).Dead;

	PENDING_INVALIDATED
		.fetch_add(Removed, std::sync::atomic::Ordering::Relaxed);

	Removed as usize
}

/// Invalidate every package cache entry when a profile/config/product/source/
/// output cross-owner path changed; unrelated changes return zero. An active
/// Full/Release bypass scope clears only the process-local `Last_Prune`
/// snapshot (pending invalidation counts stay intact) and returns 0 without
/// removing entries.
pub fn Invalidate_Cross_Owner(Root: &Path, Changed: &[String]) -> usize {
	if crate::Validate::Incremental::Bypass_Active() {
		Clear_Last_Prune();

		return 0;
	}

	if !Cross_Owner_Changed(Changed) {
		return 0;
	}

	Invalidate(Root)
}

/// One package-cache maintenance pass: cross-owner invalidation followed by a
/// bounded prune; `DryRun` is a no-op, and an active Full/Release bypass scope
/// clears only the process-local `Last_Prune` snapshot (pending invalidation
/// counts stay intact) and returns the default report without removing entries.
pub fn Maintain(Root: &Path, Changed: &[String], DryRun: bool) -> Prune_Report {
	if DryRun {
		return Prune_Report::default();
	}

	if crate::Validate::Incremental::Bypass_Active() {
		Clear_Last_Prune();

		return Prune_Report::default();
	}

	let _ = Invalidate_Cross_Owner(Root, Changed);

	Prune(Root, None, Maximum_Entries)
}

/// Last completed package cache prune report in this process (telemetry
/// snapshot for `Performance::Metrics`; no second cache or store).
pub fn Last_Prune() -> Option<Prune_Report> {
	LAST_PRUNE.lock().ok().and_then(|Guard| Guard.clone())
}

/// Pending cross-owner invalidation count not yet folded into a prune report.
pub fn Last_Invalidated() -> u64 {
	PENDING_INVALIDATED.load(std::sync::atomic::Ordering::Relaxed)
}

/// Clear only the process-local last-prune snapshot (leaving pending
/// invalidation counts intact) so a caller can tell whether its own invocation
/// produced a fresh package prune report.
pub fn Clear_Last_Prune() {
	if let Ok(mut Guard) = LAST_PRUNE.lock() {
		*Guard = None;
	}
}

/// Reset process-local prune/invalidation snapshots for test isolation.
pub fn Reset_Prune_State() {
	PENDING_INVALIDATED.store(0, std::sync::atomic::Ordering::Relaxed);

	Clear_Last_Prune();
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
