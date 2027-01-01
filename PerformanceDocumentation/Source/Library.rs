//! # PerformanceDocumentation: process-local documentation cache reuse counters
//!
//! ## Contract
//!
//! - `Row`: the documentation cache projection over the existing
//!   `Hosted::Stage::Cache` decisions of the Template index/card, Manual
//!   tree/page/icon and CoverageMatrix `--Fix` slots, plus the
//!   `Maintain.Documentation*` Stage rows folded in by
//!   `Performance::Metrics::Build`: per-kind hit/miss/uncached/why counts,
//!   reused/rendered pages, cards and icons, changed outputs and the sorted
//!   why-rebuilt histogram.
//! - `Kind`: the closed set of documentation cache kinds recorded here
//!   (`template-index`, `template-card`, `manual-tree`, `manual-page`,
//!   `manual-icon`, `coverage-matrix-fix`).
//! - `Collector`: one pure accumulator (`Record`, `Record_Reused_Pages`,
//!   `Record_Reused_Cards`, `Record_Reused_Icons`, `Snapshot`, `Clear`);
//!   `Shared()` is the one process-local instance the documentation owners
//!   publish into, and `Record` is the best-effort convenience wrapper.
//! - `Snapshot` returns `None` when no documentation cache event was recorded,
//!   so absent telemetry stays absent/incomparable rather than zero.
//! - `MUST` be pure counters plus one process-local mutex: no timers, files,
//!   second cache, table or host-specific threshold.
//!
//! ## Limits
//!
//! - Process-local snapshot of one process; cross-process comparisons pair
//!   reports from the same run class.
//! - Whole-tree Manual/Template cache hits count their reused pages/cards from
//!   the catalog/registry sizes; per-page/per-card probes record their own
//!   decisions on a whole-tree miss.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

/// The closed set of documentation cache kinds.
#[derive(
	Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub enum Kind {
	Template_Index,

	Template_Card,

	Manual_Tree,

	Manual_Page,

	Manual_Icon,

	Coverage_Matrix_Fix,
}

/// One why-rebuilt reason count.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Why_Row {
	/// Canonical `Hosted::Stage::Why_Rebuilt::As_Str` reason.
	pub Reason: String,

	/// Number of stage runs with this reason.
	pub Count: u64,
}

/// Merge one why-rebuilt histogram into a sorted target histogram.
pub fn Merge_Why(Target: &mut Vec<Why_Row>, Why: &[Why_Row]) {
	for Each in Why {
		match Target.iter_mut().find(|Row| Row.Reason == Each.Reason) {
			Some(Row) => Row.Count += Each.Count,

			None => Target.push(Each.clone()),
		}
	}

	Target.sort_by(|Left, Right| Left.Reason.cmp(&Right.Reason));
}

/// Documentation cache reuse, misses, why-rebuilt counts and changed outputs.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Row {
	pub Template_Index_Hits: u64,
	pub Template_Index_Misses: u64,
	pub Template_Card_Hits: u64,
	pub Template_Card_Misses: u64,
	pub Manual_Tree_Hits: u64,
	pub Manual_Tree_Misses: u64,
	pub Manual_Page_Hits: u64,
	pub Manual_Page_Misses: u64,
	pub Manual_Icon_Hits: u64,
	pub Manual_Icon_Misses: u64,
	pub Coverage_Matrix_Fix_Hits: u64,
	pub Coverage_Matrix_Fix_Misses: u64,
	pub Documentation_Hits: u64,
	pub Documentation_Misses: u64,
	pub Documentation_Repairs: u64,
	pub Documentation_Uncached: u64,
	pub Documentation_Changed: u64,
	pub Documentation_Failures: u64,
	pub Publish_Hits: u64,
	pub Publish_Misses: u64,
	pub Publish_Repairs: u64,
	pub Publish_Verified: u64,
	pub Publish_Failures: u64,
	pub Documentation_Gc_Runs: u64,
	pub Documentation_Gc_Pruned: u64,
	pub Publish_Gc_Pruned: u64,
	pub Reused_Pages: u64,
	pub Rendered_Pages: u64,
	pub Reused_Cards: u64,
	pub Rendered_Cards: u64,
	pub Reused_Icons: u64,
	pub Rendered_Icons: u64,
	pub Uncached: u64,
	pub Changed: u64,
	pub Why: Vec<Why_Row>,
}

impl Row {
	/// Whether no documentation cache event has been recorded.
	pub fn Is_Empty(&self) -> bool { self == &Row::default() }

	/// Merge one why-rebuilt histogram into this row.
	pub fn Merge_Why(&mut self, Why: &[Why_Row]) {
		crate::Merge_Why(&mut self.Why, Why);
	}
}

/// Pure accumulator for documentation cache events.
#[derive(Clone, Debug, Default)]
pub struct Collector {
	Row: Row,
}

impl Collector {
	/// Record one cache decision for `Kind`.
	pub fn Record(
		&mut self,

		Kind: Kind,

		Cache: Hosted::Stage::Cache_Status,

		Why: Hosted::Stage::Why_Rebuilt,

		Changed: bool,
	) {
		let Hit = Cache == Hosted::Stage::Cache_Status::Hit;

		match Kind {
			Kind::Template_Index => {
				match Hit {
					true => self.Row.Template_Index_Hits += 1,

					false => self.Row.Template_Index_Misses += 1,
				}
			},

			Kind::Template_Card => {
				match Hit {
					true => {
						self.Row.Template_Card_Hits += 1;

						self.Row.Reused_Cards += 1;
					},

					false => {
						self.Row.Template_Card_Misses += 1;

						self.Row.Rendered_Cards += 1;
					},
				}
			},

			Kind::Manual_Tree => {
				match Hit {
					true => self.Row.Manual_Tree_Hits += 1,

					false => self.Row.Manual_Tree_Misses += 1,
				}
			},

			Kind::Manual_Page => {
				match Hit {
					true => {
						self.Row.Manual_Page_Hits += 1;

						self.Row.Reused_Pages += 1;
					},

					false => {
						self.Row.Manual_Page_Misses += 1;

						self.Row.Rendered_Pages += 1;
					},
				}
			},

			Kind::Manual_Icon => {
				match Hit {
					true => {
						self.Row.Manual_Icon_Hits += 1;

						self.Row.Reused_Icons += 1;
					},

					false => {
						self.Row.Manual_Icon_Misses += 1;

						self.Row.Rendered_Icons += 1;
					},
				}
			},

			Kind::Coverage_Matrix_Fix => {
				match Hit {
					true => self.Row.Coverage_Matrix_Fix_Hits += 1,

					false => self.Row.Coverage_Matrix_Fix_Misses += 1,
				}
			},
		}

		if Cache == Hosted::Stage::Cache_Status::Uncached {
			self.Row.Uncached += 1;
		}

		if Changed {
			self.Row.Changed += 1;
		}

		self.Row.Merge_Why(&[Why_Row {
			Reason: Why.As_Str().to_string(),

			Count: 1,
		}]);
	}

	/// Count pages reused by a whole-tree Manual cache hit.
	pub fn Record_Reused_Pages(&mut self, Count: u64) {
		self.Row.Reused_Pages += Count;
	}

	/// Count cards reused by a whole-index Template cache hit.
	pub fn Record_Reused_Cards(&mut self, Count: u64) {
		self.Row.Reused_Cards += Count;
	}

	/// Count icons reused by a whole-tree Manual cache hit.
	pub fn Record_Reused_Icons(&mut self, Count: u64) {
		self.Row.Reused_Icons += Count;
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

/// Record one documentation cache decision in the shared process-local
/// collector.
pub fn Record(
	Kind: Kind,

	Cache: Hosted::Stage::Cache_Status,

	Why: Hosted::Stage::Why_Rebuilt,

	Changed: bool,
) {
	Lock().Record(Kind, Cache, Why, Changed);
}

/// Count reused pages in the shared process-local collector.
pub fn Record_Reused_Pages(Count: u64) { Lock().Record_Reused_Pages(Count); }

/// Count reused cards in the shared process-local collector.
pub fn Record_Reused_Cards(Count: u64) { Lock().Record_Reused_Cards(Count); }

/// Count reused icons in the shared process-local collector.
pub fn Record_Reused_Icons(Count: u64) { Lock().Record_Reused_Icons(Count); }

/// Snapshot the shared process-local documentation cache counters.
pub fn Snapshot() -> Option<Row> { Lock().Snapshot() }

/// Clear the shared process-local documentation cache counters.
pub fn Clear() { Lock().Clear(); }

#[cfg(test)]
mod Test {
	use super::{Collector, Kind};

	#[test]
	fn Collector_Projects_Hits_Misses_Why_And_Reuse() {
		let mut Collector = Collector::default();

		assert!(Collector.Snapshot().is_none());

		Collector.Record(
			Kind::Template_Card,
			Hosted::Stage::Cache_Status::Hit,
			Hosted::Stage::Why_Rebuilt::Current,
			false,
		);

		Collector.Record(
			Kind::Template_Card,
			Hosted::Stage::Cache_Status::Miss,
			Hosted::Stage::Why_Rebuilt::Input_Changed,
			true,
		);

		Collector.Record(
			Kind::Manual_Page,
			Hosted::Stage::Cache_Status::Hit,
			Hosted::Stage::Why_Rebuilt::Current,
			false,
		);

		Collector.Record(
			Kind::Manual_Page,
			Hosted::Stage::Cache_Status::Miss,
			Hosted::Stage::Why_Rebuilt::Output_Missing,
			true,
		);

		Collector.Record_Reused_Pages(3);

		Collector.Record_Reused_Cards(2);

		let Row = Collector.Snapshot().expect("documentation metrics");

		assert_eq!(Row.Template_Card_Hits, 1);

		assert_eq!(Row.Template_Card_Misses, 1);

		assert_eq!(Row.Manual_Page_Hits, 1);

		assert_eq!(Row.Manual_Page_Misses, 1);

		assert_eq!(Row.Reused_Cards, 3);

		assert_eq!(Row.Reused_Pages, 4);

		assert_eq!(Row.Rendered_Cards, 1);

		assert_eq!(Row.Rendered_Pages, 1);

		assert_eq!(Row.Changed, 2);

		assert!(Row.Why.iter().any(|Each| Each.Reason == "current"));

		assert!(Row.Why.iter().any(|Each| Each.Reason == "input-changed"));

		Collector.Clear();

		assert!(Collector.Snapshot().is_none());
	}
}

/// Validates one Why_Row row: Reason is required.
pub fn Validate_Why_Row(Body: &Why_Row) -> Result<(), String> {
	if Body.Reason.trim().is_empty() {
		return Err(String::from(
			"PerformanceDocumentationWhy_Row: Reason is required",
		));
	}

	Ok(())
}

// Canonical PerformanceDocumentationWhy_Row Container kind (`Body = Why_Row`).
Carrier::Define_Container_Kind!(
	Why_RowKind,
	"PerformanceDocumentationWhy_Row",
	Why_Row,
	Columns = ["Reason", "Count"],
	Validate = Validate_Why_Row
);
/// Canonical Container row for one Why_Row.
pub type Why_RowContainer = Carrier::Row<Why_RowKind>;

impl Why_Row {
	/// Wraps this Why_Row row as one canonical Container row.
	pub fn As_Container(&self) -> Why_RowContainer {
		Why_RowContainer::From_Body(
			format!("PerformanceDocumentationWhy_Row:{}", self.Reason),
			self.clone(),
		)
	}
}

// Canonical PerformanceDocumentationRow Container kind (`Body = Row`).
Carrier::Define_Container_Kind!(
	RowKind,
	"PerformanceDocumentationRow",
	Row,
	Columns = [
		"Template_Index_Hits",
		"Template_Index_Misses",
		"Template_Card_Hits",
		"Template_Card_Misses",
		"Manual_Tree_Hits",
		"Manual_Tree_Misses",
		"Manual_Page_Hits",
		"Manual_Page_Misses",
		"Manual_Icon_Hits",
		"Manual_Icon_Misses",
		"Coverage_Matrix_Fix_Hits",
		"Coverage_Matrix_Fix_Misses",
		"Documentation_Hits",
		"Documentation_Misses",
		"Documentation_Repairs",
		"Documentation_Uncached",
		"Documentation_Changed",
		"Documentation_Failures",
		"Publish_Hits",
		"Publish_Misses",
		"Publish_Repairs",
		"Publish_Verified",
		"Publish_Failures",
		"Documentation_Gc_Runs",
		"Documentation_Gc_Pruned",
		"Publish_Gc_Pruned",
		"Reused_Pages",
		"Rendered_Pages",
		"Reused_Cards",
		"Rendered_Cards",
		"Reused_Icons",
		"Rendered_Icons",
		"Uncached",
		"Changed",
		"Why"
	]
);

/// Canonical Container row for one Row.
pub type RowContainer = Carrier::Row<RowKind>;

impl Row {

	/// Wraps this Row row as one canonical Container row.
	pub fn As_Container(&self) -> RowContainer {
		RowContainer::From_Body(
			format!("PerformanceDocumentationRow:{}", self.Template_Index_Hits),

			self.clone(),
		)
	}
}

// Canonical PerformanceDocumentationCollector Container kind (`Body =
// Collector`).
Carrier::Define_Container_Kind!(
	CollectorKind,

	"PerformanceDocumentationCollector",

	Collector,

	Columns = ["Row"]
);

/// Canonical Container row for one Collector.
pub type CollectorContainer = Carrier::Row<CollectorKind>;

impl Collector {

	/// Wraps this Collector row as one canonical Container row.
	pub fn As_Container(&self) -> CollectorContainer {
		CollectorContainer::From_Body(
			String::from("PerformanceDocumentationCollector"),

			self.clone(),
		)
	}
}
