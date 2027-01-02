//! # Performance::Metrics::Test::Cache::Cache_Row_Projects_Expiry_Refusals_And_Corruption: Cache::Row::Struct projects expiry, refusals and corruption counters.

/// Cache::Row::Struct projects expiry, refusals and corruption counters.
#[test]
fn Cache_Row_Projects_Expiry_Refusals_And_Corruption() {
	let Report = Build(&Sample {
		Cache: Some(Hosted::Cache::Metrics::Snapshot {
			Hits: 4,
			Misses: 2,
			Repairs: 1,
			Skips: 1,
			Writes: 3,
			Evicted: 5,
			Expired: 2,
			Corrupt: 1,
			Corrupt_Removed: 3,
			Temps: 2,
			Objects: 1,
			Leased_Refused: 4,
			Locked_Refused: 5,
			Pruned: 8,
			..Default::default()
		}),

		..Default::default()
	});

	let Cache = Report.Cache.as_ref().expect("cache row");

	assert_eq!(Cache.Hits, 4);

	assert_eq!(Cache.Evicted, 5);

	assert_eq!(Cache.Expired, 2);

	assert_eq!(Cache.Corrupt, 1);

	assert_eq!(Cache.Corrupt_Removed, 3);

	assert_eq!(Cache.Leased_Refused, 4);

	assert_eq!(Cache.Locked_Refused, 5);

	assert_eq!(Cache.Pruned, 8);

	assert_eq!(crate::Performance::Metrics::Budget::Value::Fn(&Report, "cache.evicted"), Some(5));

	assert_eq!(crate::Performance::Metrics::Budget::Value::Fn(&Report, "cache.corrupt"), Some(4));

	assert_eq!(crate::Performance::Metrics::Budget::Value::Fn(&Report, "cache.gc-pruned"), Some(8));

	let Lines = Render_JSONL(&Report);

	assert!(Lines.lines().any(|Each| {
		Each.contains("\"kind\":\"cache\"")
			&& Each.contains("\"Expired\":2")
			&& Each.contains("\"Leased_Refused\":4")
			&& Each.contains("\"Locked_Refused\":5")
			&& Each.contains("\"Corrupt_Removed\":3")
	}));

	let JSON = Render_JSON(&Report);

	assert!(JSON.contains("\"Expired\": 2"));

	assert!(JSON.contains("\"Leased_Refused\": 4"));
}

use crate::Performance::Metrics::Build::Fn as Build;
use crate::Performance::Metrics::Render::JSON::Fn as Render_JSON;
use crate::Performance::Metrics::Render::JSONL::Fn as Render_JSONL;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
