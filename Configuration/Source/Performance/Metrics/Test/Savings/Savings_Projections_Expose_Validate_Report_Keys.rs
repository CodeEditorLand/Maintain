//! # Performance::Metrics::Test::Savings::Savings_Projections_Expose_Validate_Report_Keys: Savings projections expose Validate report keys.

/// Savings projections expose Validate report keys.
#[test]
fn Savings_Projections_Expose_Validate_Report_Keys() {
	let Report = Build(&Sample {
		Stages: vec![Record(
			"Maintain.Gate",
			"Element/Maintain/Configuration/Source/Gate.rs",
			Hosted::Stage::Cache_Status::Miss,
			Hosted::Stage::Why_Rebuilt::Cold,
			9,
		)],

		..Default::default()
	});

	let Cache = crate::Performance::Metrics::Savings::Cache::Fn(&Report);

	for Key in [
		"by_stage", "failed", "hits", "misses", "passed", "repairs",
		"reused", "skips", "total", "uncached",
	] {
		assert!(Cache.get(Key).is_some(), "cache key {Key}");
	}

	let Run = crate::Performance::Metrics::Savings::Run::Fn(&Report, "Maintain.Gate");

	for Key in [
		"failed",
		"hit_wall_millis",
		"hits",
		"misses",
		"prefix",
		"rebuild_wall_millis",
		"repairs",
		"runs",
		"skips",
		"uncached",
	] {
		assert!(Run.get(Key).is_some(), "run key {Key}");
	}

	let Savings = crate::Performance::Metrics::Savings::JSON::Fn(&Report, None, "Maintain.Gate");

	for Key in ["cache", "run", "selection"] {
		assert!(Savings.get(Key).is_some(), "savings key {Key}");
	}
}

use crate::Performance::Metrics::Build::Fn as Build;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
use crate::Performance::Metrics::Test::Record::Fn as Record;
