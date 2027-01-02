//! # Performance::Metrics::Budget::Test::Value::Measure_Projects_Cache_Fact_Selection_And_Execution: Measure projects cache, fact scan, selection and execution metrics.

/// Measure projects cache, fact scan, selection and execution metrics.
#[test]
fn Measure_Projects_Cache_Fact_Selection_And_Execution() {
	let Sample = Sample {
		Cache: Some(Hosted::Cache::Metrics::Snapshot {
			Hits: 3,
			Misses: 1,
			Evicted: 2,
			..Default::default()
		}),

		Fact_Scan: Some(Hosted::FactScan::Stats::FactScanStatsRow {
			Index_Misses: 4,
			Cache_Errors: 1,
			Bytes_Read: 500,
			..Default::default()
		}),

		Selection: Some(crate::Performance::Metrics::Selection::Counts::Struct {
			Selected_Total: 9,
			..Default::default()
		}),

		Execution: Some(Hosted::Execution::Metrics::Snapshot {
			Normal: Hosted::Execution::Metrics::LaneSnapshot {
				Rejected: 2,
				Panicked: 1,
				..Default::default()
			},

			..Default::default()
		}),

		..Default::default()
	};

	let Report = Build(&Sample);

	assert_eq!(Value(&Report, "cache.miss-basis-points"), Some(2500));

	assert_eq!(Value(&Report, "cache.evicted"), Some(2));

	assert_eq!(Value(&Report, "fact.index-misses"), Some(4));

	assert_eq!(Value(&Report, "fact.bytes-read"), Some(500));

	assert_eq!(Value(&Report, "selection.selected-total"), Some(9));

	assert_eq!(Value(&Report, "execution.rejected"), Some(2));

	assert_eq!(Value(&Report, "execution.panicked-dropped"), Some(1));
}

use crate::Performance::Metrics::Budget::Value::Fn as Value;
use crate::Performance::Metrics::Build::Fn as Build;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
