//! # Test::Provenance::Metrics::PerformanceMetricsFoldRetiredShardStageRowsWithEmptyRoot: a retired shard stage row without a current store root folds into an empty-root shard provenance row.

/// A retired shard stage row without a current store root folds into an empty-root shard provenance row.
#[test]
fn PerformanceMetricsFoldRetiredShardStageRowsWithEmptyRoot() {
	let Stage = Hosted::Stage::Record::From(
		"Maintain.Provenance.Shard.Retired",
		"Element/Maintain/Configuration/Source/Provenance/Shard.rs",
		Hosted::Stage::Measured { Wall_Millis: 7, ..Default::default() },
		Hosted::Stage::Detail::New(
			Hosted::Stage::Cache_Status::Miss,
			Hosted::Stage::Why_Rebuilt::Cold,
		),
	);

	let Sample = LibraryMaintain::Performance::Metrics::Sample::Input::Struct {
		Stages: vec![Stage],

		..Default::default()
	};

	let Report = LibraryMaintain::Performance::Metrics::Build::Fn(&Sample);

	let Verification =
		Report.Verification.as_ref().expect("verification metrics");

	let Retired = Verification
		.Shard_Provenance
		.iter()
		.find(|Each| Each.Shard == "Retired")
		.expect("retired shard provenance row");

	assert!(Retired.Root.is_empty());

	assert_eq!(Retired.Runs, 1);

	assert_eq!(Retired.Misses, 1);

	assert_eq!(Retired.Recomputed, 1);

	assert_eq!(Verification.Shard_Provenance_Runs, 1);

	assert_eq!(Verification.Shard_Provenance_Recomputed, 1);

	assert_eq!(Verification.Shard_Provenance_Wall_Millis, 7);

	let JSONL =
		LibraryMaintain::Performance::Metrics::Render::JSONL::Fn(&Report);

	assert!(JSONL.lines().any(|Each| {
		Each.contains("\"kind\":\"shard-provenance\"")
			&& Each.contains("Retired")
	}));

	let Stage_Lines =
		LibraryMaintain::Performance::Command::Stage_Row_Detail_Text(
			&Report.Stages[0],
		);

	assert_eq!(Stage_Lines.len(), 2);

	assert!(
		Stage_Lines[0]
			.contains("stage-detail Maintain.Provenance.Shard.Retired")
	);

	assert!(Stage_Lines[1].contains("reason=cold count=1"));
}
