//! # Performance::Metrics::Package: process-local package copy and stage metrics counters
//!
//! ## Contract
//!
//! - `Row`: the package copy/stage projection over the `Build::Package`
//!   `Copy_Decision`/`Stage_Decision` events: per-kind copy and full-stage
//!   cache hit/repair/miss/skip/uncached counts, why-rebuilt histograms,
//!   changed counts, file `Reused`/`Copied`/`Removed` counts and bytes, and
//!   wall milliseconds (sum and maximum).
//! - `Collector`: one pure accumulator (`Record_Copy`, `Record_Stage`,
//!   `Snapshot`, `Clear`); `Shared()` is the one process-local instance the
//!   package stage publishes into, and `Record_Copy`/`Record_Stage` are the
//!   best-effort convenience wrappers.
//! - `Fold_Stage_Row`: folds one `Maintain.Package` or `Maintain.Package.Copy`
//!   `Hosted::Stage::Record` row into the same `Row` for trace-only reports
//!   where the process-local collector is absent;
//!   `Performance::Metrics::Build::Fn` uses the collector row when present and
//!   never double-counts stage rows.
//! - `Snapshot` returns `None` when no package event was recorded, so absent
//!   telemetry stays absent/incomparable rather than zero.
//! - `MUST` be pure counters plus one process-local mutex: no timers, files,
//!   second cache, table or host-specific threshold.
//!
//! ## Limits
//!
//! - Process-local snapshot of one process; cross-process comparisons pair
//!   reports from the same run class.
//! - Copy wall time is the copy materialization measurement; stage wall time is
//!   the full package stage measurement (which includes the copy), so the two
//!   are intentionally separate rows.

/// Package copy and full-stage cache, reuse, copy and wall metrics.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Row {
	/// Copy-stage cache hits.
	pub Copy_Hits: u64,

	/// Copy-stage cache repairs.
	pub Copy_Repairs: u64,

	/// Copy-stage cache misses.
	pub Copy_Misses: u64,

	/// Copy-stage cache skips.
	pub Copy_Skips: u64,

	/// Copy-stage uncached runs.
	pub Copy_Uncached: u64,

	/// Full-stage cache hits.
	pub Stage_Hits: u64,

	/// Full-stage cache repairs.
	pub Stage_Repairs: u64,

	/// Full-stage cache misses.
	pub Stage_Misses: u64,

	/// Full-stage cache skips.
	pub Stage_Skips: u64,

	/// Full-stage uncached runs.
	pub Stage_Uncached: u64,

	/// Unchanged `app/` files reused from the previous package tree.
	pub Reused: u64,

	/// Changed or new `app/` files copied from the package source.
	pub Copied: u64,

	/// Previous `app/` files dropped by the swap.
	pub Removed: u64,

	/// Bytes of reused `app/` files.
	pub Reused_Bytes: u64,

	/// Bytes of copied `app/` files.
	pub Copied_Bytes: u64,

	/// Total copy materialization wall milliseconds.
	pub Copy_Wall_Millis: u64,

	/// Maximum copy materialization wall milliseconds of one run.
	pub Copy_Wall_Millis_Max: u64,

	/// Total full package stage wall milliseconds.
	pub Stage_Wall_Millis: u64,

	/// Maximum full package stage wall milliseconds of one run.
	pub Stage_Wall_Millis_Max: u64,

	/// Copy runs that changed an output.
	pub Copy_Changed: u64,

	/// Full-stage runs that changed an output.
	pub Stage_Changed: u64,

	/// Copy-stage why-rebuilt histogram sorted by reason.
	pub Copy_Why: Vec<crate::Performance::Metrics::Why_Row::Why_Row>,

	/// Full-stage why-rebuilt histogram sorted by reason.
	pub Stage_Why: Vec<crate::Performance::Metrics::Why_Row::Why_Row>,
}

impl Row {
	/// Whether no package event has been recorded.
	pub fn Is_Empty(&self) -> bool { self == &Row::default() }

	/// Merge one copy why-rebuilt histogram into this row.
	pub fn Merge_Copy_Why(
		&mut self,
		Why: &[crate::Performance::Metrics::Why_Row::Why_Row],
	) {
		crate::Performance::Metrics::Why_Row::Merge_Why(&mut self.Copy_Why, Why);
	}

	/// Merge one full-stage why-rebuilt histogram into this row.
	pub fn Merge_Stage_Why(
		&mut self,
		Why: &[crate::Performance::Metrics::Why_Row::Why_Row],
	) {
		crate::Performance::Metrics::Why_Row::Merge_Why(&mut self.Stage_Why, Why);
	}

	/// Fold one `Maintain.Package*` stage row into this package row.
	pub fn Fold_Stage_Row(
		&mut self,
		Copy: bool,
		Stage: &crate::Performance::Metrics::Stage::Row::Struct,
	) {
		if Copy {
			self.Copy_Hits += Stage.Hits;

			self.Copy_Repairs += Stage.Repairs;

			self.Copy_Misses += Stage.Misses;

			self.Copy_Skips += Stage.Skips;

			self.Copy_Uncached += Stage.Uncached;

			self.Copy_Changed += Stage.Changed;

			self.Copy_Wall_Millis += Stage.Wall_Millis;

			self.Copy_Wall_Millis_Max =
				self.Copy_Wall_Millis_Max.max(Stage.Wall_Millis_Max);

			self.Merge_Copy_Why(&Stage.Why);
		} else {
			self.Stage_Hits += Stage.Hits;

			self.Stage_Repairs += Stage.Repairs;

			self.Stage_Misses += Stage.Misses;

			self.Stage_Skips += Stage.Skips;

			self.Stage_Uncached += Stage.Uncached;

			self.Stage_Changed += Stage.Changed;

			self.Stage_Wall_Millis += Stage.Wall_Millis;

			self.Stage_Wall_Millis_Max =
				self.Stage_Wall_Millis_Max.max(Stage.Wall_Millis_Max);

			self.Merge_Stage_Why(&Stage.Why);
		}
	}
}

/// Pure accumulator for package copy and full-stage events.
#[derive(Clone, Debug, Default)]
pub struct Collector {
	Row: Row,
}

impl Collector {
	/// Record one copy materialization decision and its per-file counts.
	pub fn Record_Copy(
		&mut self,

		Cache: Hosted::Stage::Cache_Status,

		Why: Hosted::Stage::Why_Rebuilt,

		Changed: bool,

		Reused: u64,

		Copied: u64,

		Removed: u64,

		Reused_Bytes: u64,

		Copied_Bytes: u64,

		Wall_Millis: u64,
	) {
		match Cache {
			Hosted::Stage::Cache_Status::Hit => self.Row.Copy_Hits += 1,

			Hosted::Stage::Cache_Status::Repair => self.Row.Copy_Repairs += 1,

			Hosted::Stage::Cache_Status::Miss => self.Row.Copy_Misses += 1,

			Hosted::Stage::Cache_Status::Skip => self.Row.Copy_Skips += 1,

			Hosted::Stage::Cache_Status::Uncached => {
				self.Row.Copy_Uncached += 1
			},
		}

		self.Row.Reused += Reused;

		self.Row.Copied += Copied;

		self.Row.Removed += Removed;

		self.Row.Reused_Bytes += Reused_Bytes;

		self.Row.Copied_Bytes += Copied_Bytes;

		self.Row.Copy_Wall_Millis += Wall_Millis;

		self.Row.Copy_Wall_Millis_Max =
			self.Row.Copy_Wall_Millis_Max.max(Wall_Millis);

		if Changed {
			self.Row.Copy_Changed += 1;
		}

		self.Row.Merge_Copy_Why(&[crate::Performance::Metrics::Why_Row::Why_Row {
			Reason: Why.As_Str().to_string(),

			Count: 1,
		}]);
	}

	/// Record one full package stage decision and its wall time.
	pub fn Record_Stage(
		&mut self,

		Cache: Hosted::Stage::Cache_Status,

		Why: Hosted::Stage::Why_Rebuilt,

		Changed: bool,

		Wall_Millis: u64,
	) {
		match Cache {
			Hosted::Stage::Cache_Status::Hit => self.Row.Stage_Hits += 1,

			Hosted::Stage::Cache_Status::Repair => self.Row.Stage_Repairs += 1,

			Hosted::Stage::Cache_Status::Miss => self.Row.Stage_Misses += 1,

			Hosted::Stage::Cache_Status::Skip => self.Row.Stage_Skips += 1,

			Hosted::Stage::Cache_Status::Uncached => {
				self.Row.Stage_Uncached += 1
			},
		}

		self.Row.Stage_Wall_Millis += Wall_Millis;

		self.Row.Stage_Wall_Millis_Max =
			self.Row.Stage_Wall_Millis_Max.max(Wall_Millis);

		if Changed {
			self.Row.Stage_Changed += 1;
		}

		self.Row.Merge_Stage_Why(&[crate::Performance::Metrics::Why_Row::Why_Row {
			Reason: Why.As_Str().to_string(),

			Count: 1,
		}]);
	}

	/// Snapshot the row when at least one event was recorded.
	pub fn Snapshot(&self) -> Option<Row> {
		match self.Row.Is_Empty() {
			true => None,

			false => Some(self.Row.clone()),
		}
	}

	/// Clear every recorded counter.
	pub fn Clear(&mut self) { self.Row = Row::default(); }
}

fn Shared() -> &'static std::sync::Mutex<Collector> {
	static SHARED: std::sync::OnceLock<std::sync::Mutex<Collector>> =
		std::sync::OnceLock::new();

	SHARED.get_or_init(|| std::sync::Mutex::new(Collector::default()))
}

fn Lock() -> std::sync::MutexGuard<'static, Collector> {
	Shared().lock().unwrap_or_else(|Poisoned| Poisoned.into_inner())
}

/// Record one package copy materialization decision in the shared collector.
pub fn Record_Copy(
	Cache: Hosted::Stage::Cache_Status,

	Why: Hosted::Stage::Why_Rebuilt,

	Changed: bool,

	Reused: u64,

	Copied: u64,

	Removed: u64,

	Reused_Bytes: u64,

	Copied_Bytes: u64,

	Wall_Millis: u64,
) {
	Lock().Record_Copy(
		Cache,
		Why,
		Changed,
		Reused,
		Copied,
		Removed,
		Reused_Bytes,
		Copied_Bytes,
		Wall_Millis,
	);
}

/// Record one full package stage decision in the shared collector.
pub fn Record_Stage(
	Cache: Hosted::Stage::Cache_Status,

	Why: Hosted::Stage::Why_Rebuilt,

	Changed: bool,

	Wall_Millis: u64,
) {
	Lock().Record_Stage(Cache, Why, Changed, Wall_Millis);
}

/// Snapshot the shared process-local package copy/stage counters.
pub fn Snapshot() -> Option<Row> { Lock().Snapshot() }

/// Clear the shared process-local package copy/stage counters.
pub fn Clear() { Lock().Clear(); }

#[cfg(test)]
mod Test {
	use super::Collector;

	#[test]
	fn Collector_Projects_Copy_Stage_Counts_Why_Bytes_And_Wall() {
		let mut Collector = Collector::default();

		assert!(Collector.Snapshot().is_none());

		Collector.Record_Copy(
			Hosted::Stage::Cache_Status::Miss,
			Hosted::Stage::Why_Rebuilt::Cold,
			true,
			3,
			2,
			1,
			30,
			20,
			5,
		);

		Collector.Record_Copy(
			Hosted::Stage::Cache_Status::Hit,
			Hosted::Stage::Why_Rebuilt::Current,
			false,
			4,
			0,
			0,
			40,
			0,
			2,
		);

		Collector.Record_Stage(
			Hosted::Stage::Cache_Status::Miss,
			Hosted::Stage::Why_Rebuilt::Input_Changed,
			true,
			9,
		);

		Collector.Record_Stage(
			Hosted::Stage::Cache_Status::Hit,
			Hosted::Stage::Why_Rebuilt::Current,
			false,
			1,
		);

		let Row = Collector.Snapshot().expect("package metrics");

		assert_eq!(Row.Copy_Hits, 1);

		assert_eq!(Row.Copy_Misses, 1);

		assert_eq!(Row.Stage_Hits, 1);

		assert_eq!(Row.Stage_Misses, 1);

		assert_eq!(Row.Reused, 7);

		assert_eq!(Row.Copied, 2);

		assert_eq!(Row.Removed, 1);

		assert_eq!(Row.Reused_Bytes, 70);

		assert_eq!(Row.Copied_Bytes, 20);

		assert_eq!(Row.Copy_Wall_Millis, 7);

		assert_eq!(Row.Copy_Wall_Millis_Max, 5);

		assert_eq!(Row.Stage_Wall_Millis, 10);

		assert_eq!(Row.Stage_Wall_Millis_Max, 9);

		assert_eq!(Row.Copy_Changed, 1);

		assert_eq!(Row.Stage_Changed, 1);

		assert!(Row.Copy_Why.iter().any(|Each| Each.Reason == "cold"));

		assert!(Row.Copy_Why.iter().any(|Each| Each.Reason == "current"));

		assert!(
			Row.Stage_Why.iter().any(|Each| Each.Reason == "input-changed")
		);

		Collector.Clear();

		assert!(Collector.Snapshot().is_none());
	}
}
