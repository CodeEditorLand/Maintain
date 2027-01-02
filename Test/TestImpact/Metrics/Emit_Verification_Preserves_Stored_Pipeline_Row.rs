//! # Test::TestImpact::Metrics::Emit_Verification_Preserves_Stored_Pipeline_Row: Emit verification preserves the stored pipeline row.

/// Emit verification preserves the stored pipeline row.
#[test]
fn Emit_Verification_Preserves_Stored_Pipeline_Row() {
	let _Serial = Serial::Fn();

	let Temp = Temp("emit-pipeline-preserve");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Pipeline = LibraryMaintain::Build::Pipeline::Report::Struct {
		Selection: Some(
			LibraryMaintain::Build::Pipeline::Selection::Enum::Regenerate,
		),

		Stages: vec![LibraryMaintain::Build::Pipeline::Stage_Outcome::Struct {
			Stage: LibraryMaintain::Build::Pipeline::Stage::Enum::Gate,

			ID: LibraryMaintain::Build::Pipeline::Stage::Enum::Gate.ID().to_string(),

			Status: LibraryMaintain::Build::Pipeline::Status::Enum::Ran,

			Cache: Some(Hosted::Stage::Cache_Status::Uncached),

			Why: Some(Hosted::Stage::Why_Rebuilt::Cache_Disabled),

			Changed: true,

			Detail: String::from("full"),
		}],

		Passed: true,

		Bypass: true,

		Verification_Prune: None,

		Impact: None,

		Shard_Provenance: None,

		Certificate_Outcomes: None,
	};

	LibraryMaintain::Performance::Metrics::Emit::Pipeline::Fn(Root, &Pipeline)
		.expect("emit pipeline metrics");

	LibraryMaintain::Performance::Metrics::Emit::Verification::Fn(
		Root,

		None,

		Some(LibraryMaintain::Performance::Metrics::Selection::Test::Struct::default()),

		Some(2),
	)
	.expect("emit verification metrics");

	let Report =
		LibraryMaintain::Performance::Metrics::Store::Report::Read(Root)
			.expect("read metrics report")
			.expect("stored metrics report");

	let Row = Report.Pipeline.as_ref().expect("pipeline row preserved");

	assert!(Row.Bypass);

	assert_eq!(Row.Selection.as_deref(), Some("regenerate"));

	assert_eq!(Row.Stages.len(), 1);

	assert_eq!(Row.Stages[0].Stage, "gate");

	assert_eq!(Row.Stages[0].Status, "ran");

	assert_eq!(Row.Stages[0].Cache.as_deref(), Some("uncached"));

	assert_eq!(Row.Stages[0].Why.as_deref(), Some("cache-disabled"));

	assert_eq!(
		Report.Verification.as_ref().map(|Each| Each.Parallel_Lanes),
		Some(2)
	);

	let Lines =
		LibraryMaintain::Performance::Metrics::Render::JSONL::Fn(&Report);

	assert!(Lines.lines().any(|Each| {
		Each.contains("\"kind\":\"pipeline\"")
			&& Each.contains("\"Bypass\":true")
	}));

	assert!(
		Lines.lines().any(|Each| Each.contains("\"kind\":\"verification\""))
	);
}

use TestSupport::{Environment, Serial};

use crate::Support::Temp::Fn as Temp;
