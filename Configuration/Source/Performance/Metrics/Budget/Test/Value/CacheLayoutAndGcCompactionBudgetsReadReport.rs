//! # Performance::Metrics::Budget::Test::Value::CacheLayoutAndGcCompactionBudgetsReadReport: Cache layout and GC/compaction budgets read the report.

/// Cache layout and GC/compaction budgets read the report.
#[test]
fn CacheLayoutAndGcCompactionBudgetsReadReport() {
	let Report = Build(&Sample {
		Cache: Some(Hosted::Cache::Metrics::Snapshot {
			Pruned: 5,
			Objects: 2,
			Temps: 3,
			Compaction_Reclaimed_Bytes: 4096,
			Garbage_Removed: 4,
			Corruption_Isolated: 1,
			..Default::default()
		}),

		Cache_Layout: vec![
			crate::Performance::Metrics::Cache::Layout::Struct {
				Kind: String::from("stage-cache"),
				Entries: 2,
				Objects: 1,
				Total_Bytes: 180,
				Collects: 3,
				Last_Corrupt_Removed: 1,
				..Default::default()
			},
			crate::Performance::Metrics::Cache::Layout::Struct {
				Kind: String::from("rest-build-cache"),
				Entries: 1,
				Objects: 2,
				Total_Bytes: 100,
				Collects: 2,
				..Default::default()
			},
		],

		..Default::default()
	});

	assert_eq!(Value(&Report, "cache.gc-pruned"), Some(5));

	assert_eq!(Value(&Report, "cache.gc-objects"), Some(2));

	assert_eq!(Value(&Report, "cache.gc-temps"), Some(3));

	assert_eq!(
		Value(&Report, "cache.compaction-reclaimed-bytes"),
		Some(4096)
	);

	assert_eq!(Value(&Report, "cache.garbage-removed"), Some(4));

	assert_eq!(Value(&Report, "cache.corruption-isolated"), Some(1));

	assert_eq!(Value(&Report, "cache.layout-bytes"), Some(280));

	assert_eq!(Value(&Report, "cache.layout-entries"), Some(3));

	assert_eq!(Value(&Report, "cache.layout-objects"), Some(3));

	assert_eq!(Value(&Report, "cache.layout-collects"), Some(5));

	assert_eq!(Value(&Report, "cache.layout-corrupt-removed"), Some(1));

	let Empty = Build(&Sample::default());

	assert_eq!(Value(&Empty, "cache.layout-bytes"), None);

	assert_eq!(Value(&Empty, "cache.layout-entries"), None);

	assert_eq!(Value(&Empty, "cache.gc-pruned"), None);
}

use crate::Performance::Metrics::Budget::Value::Fn as Value;
use crate::Performance::Metrics::Build::Fn as Build;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
