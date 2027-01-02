//! # Test::Performance::Metrics::Pipeline::Metrics_Pipeline_Row_Text_Projects_Impact_And_Prune_Additively: pipeline row text projects impact and prune snapshots additively.

/// Pipeline row text projects impact and prune snapshots additively.
#[test]
fn Metrics_Pipeline_Row_Text_Projects_Impact_And_Prune_Additively() {
	use LibraryMaintain::Performance::{Command, Metrics};

	let Prune = LibraryMaintain::Validate::Incremental::Prune_Report {
		Scanned: 5,

		Kept: 3,

		Pruned: 2,

		Corrupt: 1,

		Failed: 0,

		Reclaimed_Bytes: 1024,

		Invalidated: 1,

		..Default::default()
	};

	let mut Closure = LibraryMaintain::Validate::Impact::Closure::Empty(
		LibraryMaintain::Validate::Select::Mode::Full,
	);

	Closure.Owners.push(String::from("Maintain"));

	Closure.Fact_Families.push(String::from("Service"));

	Closure.Producers.push(String::from("Maintain.Codegen"));

	Closure.Artifacts.push(String::from("Generated/Table.ts"));

	Closure.Stages.push(String::from("gate"));

	Closure.Shards.push(String::from("Contract"));

	Closure.Reasons.push(String::from("changed"));

	let Report = LibraryMaintain::Build::Pipeline::Report::Struct {
		Selection: Some(
			LibraryMaintain::Build::Pipeline::Selection::Enum::Regenerate,
		),

		Stages: Vec::new(),

		Passed: true,

		Bypass: false,

		Verification_Prune: Some(Prune),

		Impact: Some(Closure),

		Shard_Provenance: None,

		Certificate_Outcomes: None,
	};

	let Row = Metrics::Pipeline::Row::Struct::From_Report(&Report);

	let Lines = Command::Pipeline_Row_Text(&Row);

	assert_eq!(Lines, Command::Pipeline_Row_Text(&Row));

	assert_eq!(Lines.len(), 2);

	assert_eq!(
		Lines[0],
		"  pipeline-impact: mode=full full_fallback=false owners=1 fact_families=1 producers=1 artifacts=1 stages=1 shards=1 cross_owner=0 cross_shard=0 reasons=1 total=6"
	);

	assert_eq!(
		Lines[1],
		"  pipeline-verification-prune: scanned=5 kept=3 pruned=2 corrupt=1 failed=0 reclaimed_bytes=1024 invalidated=1 namespaces=0"
	);

	assert!(
		Command::Pipeline_Row_Text(&Metrics::Pipeline::Row::Struct::default())
			.is_empty()
	);

	let Only_Impact = LibraryMaintain::Build::Pipeline::Report::Struct {
		Selection: None,

		Stages: Vec::new(),

		Passed: true,

		Bypass: false,

		Verification_Prune: None,

		Impact: Report.Impact.clone(),

		Shard_Provenance: None,

		Certificate_Outcomes: None,
	};

	let Impact_Lines = Command::Pipeline_Row_Text(
		&Metrics::Pipeline::Row::Struct::From_Report(&Only_Impact),
	);

	assert_eq!(Impact_Lines.len(), 1);

	assert!(Impact_Lines[0].starts_with("  pipeline-impact: mode=full"));

	let Only_Prune = LibraryMaintain::Build::Pipeline::Report::Struct {
		Selection: None,

		Stages: Vec::new(),

		Passed: true,

		Bypass: false,

		Verification_Prune: Report.Verification_Prune.clone(),

		Impact: None,

		Shard_Provenance: None,

		Certificate_Outcomes: None,
	};

	let Prune_Lines = Command::Pipeline_Row_Text(
		&Metrics::Pipeline::Row::Struct::From_Report(&Only_Prune),
	);

	assert_eq!(Prune_Lines.len(), 1);

	assert!(
		Prune_Lines[0].starts_with("  pipeline-verification-prune: scanned=5")
	);
}
