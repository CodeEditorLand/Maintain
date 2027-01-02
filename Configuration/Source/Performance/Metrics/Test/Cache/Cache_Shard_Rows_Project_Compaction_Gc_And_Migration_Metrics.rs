//! # Performance::Metrics::Test::Cache::Cache_Shard_Rows_Project_Compaction_Gc_And_Migration_Metrics: Cache shard rows project compaction, GC and migration metrics.

/// Cache shard rows project compaction, GC and migration metrics.
#[test]
fn Cache_Shard_Rows_Project_Compaction_Gc_And_Migration_Metrics() {
	let Snapshot = Hosted::Cache::Metrics::Snapshot {
		Garbage_Removed: 3,

		Garbage_Errors: 1,

		Migration_Migrated: 4,

		Migration_Kept: 2,

		Migration_Undecodable: 1,

		Migration_Rolled_Back: 1,

		Corruption_Isolated: 1,
		..Default::default()
	};

	let Shard = Hosted::Cache::Metrics::Shard_Snapshot {
		Label: String::from("fact-cache/base"),

		Compactions: 2,

		Compaction_Skipped: 1,

		Compaction_Reclaimed_Bytes: 4096,

		Garbage_Removed: 3,

		Migration_Migrated: 4,

		Migration_Kept: 2,

		Migration_Undecodable: 1,

		Migration_Rolled_Back: 1,

		Corruption_Isolated: 1,
		..Default::default()
	};

	let Report = Build(&Sample {
		Cache: Some(Snapshot),
		Shards: Some(vec![Shard]),
		..Default::default()
	});

	let Cache = Report.Cache.as_ref().expect("cache row");

	assert_eq!(Cache.Garbage_Removed, 3);

	assert_eq!(Cache.Garbage_Errors, 1);

	assert_eq!(Cache.Migration_Migrated, 4);

	assert_eq!(Cache.Migration_Kept, 2);

	assert_eq!(Cache.Migration_Undecodable, 1);

	assert_eq!(Cache.Migration_Rolled_Back, 1);

	assert_eq!(Cache.Corruption_Isolated, 1);

	assert_eq!(Cache.Shards.len(), 1);

	assert_eq!(Cache.Shards[0].Label, "fact-cache/base");

	assert_eq!(Cache.Shards[0].Compactions, 2);

	assert_eq!(Cache.Shards[0].Compaction_Skipped, 1);

	assert_eq!(Cache.Shards[0].Compaction_Reclaimed_Bytes, 4096);

	assert_eq!(Cache.Shards[0].Migration_Undecodable, 1);

	assert!(Render_JSON(&Report).contains("fact-cache/base"));

	let Lines = Render_JSONL(&Report);

	assert!(Lines.lines().any(|Each| {
		Each.contains("\"cache\"") && Each.contains("fact-cache/base")
	}));
}

use crate::Performance::Metrics::Build::Fn as Build;
use crate::Performance::Metrics::Render::JSON::Fn as Render_JSON;
use crate::Performance::Metrics::Render::JSONL::Fn as Render_JSONL;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
