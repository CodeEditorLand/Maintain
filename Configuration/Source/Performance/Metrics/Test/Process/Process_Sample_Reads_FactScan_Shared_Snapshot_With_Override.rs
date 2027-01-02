//! # Performance::Metrics::Test::Process::Process_Sample_Reads_FactScan_Shared_Snapshot_With_Override: Sample::Process::Fn reads the shared FactScan snapshot with an explicit override.

/// Sample::Process::Fn reads the shared FactScan snapshot with an explicit override.
#[test]
fn Process_Sample_Reads_FactScan_Shared_Snapshot_With_Override() {
	let Metrics = Hosted::FactScan::Metrics::Shared();

	Metrics.Clear();

	assert!(crate::Performance::Metrics::Sample::Process::Fn(None, None).Fact_Scan.is_none());

	Metrics.Record(&Hosted::FactScan::Stats::FactScanStatsRow {
		Files: 5,
		Index_Misses: 4,
		Garbage_Collected: 2,
		..Default::default()
	});

	let Sampled = crate::Performance::Metrics::Sample::Process::Fn(None, None);

	let Fact = Sampled.Fact_Scan.as_ref().expect("fact snapshot");

	assert_eq!(Fact.Files, 5);

	assert_eq!(Fact.Index_Misses, 4);

	assert_eq!(Fact.Garbage_Collected, 2);

	let Report = Build(&Sampled);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Report,
			"fact.index-misses"
		),
		Some(4)
	);

	let Override = crate::Performance::Metrics::Sample::Process::Fn(
		None,
		Some(Hosted::FactScan::Stats::FactScanStatsRow {
			Files: 9,
			..Default::default()
		}),
	);

	assert_eq!(Override.Fact_Scan.expect("override").Files, 9);

	Metrics.Clear();

	assert!(crate::Performance::Metrics::Sample::Process::Fn(None, None).Fact_Scan.is_none());
}

use crate::Performance::Metrics::Build::Fn as Build;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
use crate::Performance::Metrics::Test::Record::Fn as Record;
