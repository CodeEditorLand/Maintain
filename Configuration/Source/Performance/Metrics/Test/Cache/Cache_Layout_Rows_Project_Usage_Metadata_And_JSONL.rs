//! # Performance::Metrics::Test::Cache::Cache_Layout_Rows_Project_Usage_Metadata_And_JSONL: Cache::Layout::Rows projects usage, metadata and JSONL rows.

/// Cache::Layout::Rows projects usage, metadata and JSONL rows.
#[test]
fn Cache_Layout_Rows_Project_Usage_Metadata_And_JSONL() {
	let Root = std::env::temp_dir().join(format!(
		"land-performance-cache-layout-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("scratch root");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\n")
		.expect("manifest");

	let Stage = Hosted::Cache::Layout::Directory(
		&Root,
		Hosted::Cache::Layout::Kind::Stage,
	);

	std::fs::create_dir_all(&Stage).expect("stage cache dir");

	assert!(Hosted::Cache::Metadata::Record(
		&Stage,
		"stage-cache",
		&Hosted::Cache::Metadata::Last {
			Evicted: 2,
			Corrupt_Removed: 1,
			..Default::default()
		},
	));

	let Rows = crate::Performance::Metrics::Cache::Layout::Rows(&Root);

	assert_eq!(Rows.len(), Hosted::Cache::Layout::All().len());

	let Stage_Row = Rows
		.iter()
		.find(|Each| Each.Kind == "stage-cache")
		.expect("stage row");

	assert!(Stage_Row.Present);

	assert_eq!(Stage_Row.Collects, 1);

	assert_eq!(Stage_Row.Last_Evicted, 2);

	assert_eq!(Stage_Row.Last_Corrupt_Removed, 1);

	assert_eq!(
		Stage_Row.Limits_Prefix.as_deref(),
		Some("LAND_STAGE_CACHE")
	);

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

		Cache_Layout: Rows,
		..Default::default()
	});

	assert_eq!(
		Report.Cache_Layout.len(),
		Hosted::Cache::Layout::All().len()
	);

	let Lines = Render_JSONL(&Report);

	assert!(Lines.lines().any(|Each| {
		Each.contains("\"kind\":\"cache-layout\"")
			&& Each.contains("stage-cache")
	}));

	assert!(Render_JSON(&Report).contains("stage-cache"));

	let _ = std::fs::remove_dir_all(&Root);
}

use crate::Performance::Metrics::Build::Fn as Build;
use crate::Performance::Metrics::Render::JSON::Fn as Render_JSON;
use crate::Performance::Metrics::Render::JSONL::Fn as Render_JSONL;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
use crate::Performance::Metrics::Test::Record::Fn as Record;
