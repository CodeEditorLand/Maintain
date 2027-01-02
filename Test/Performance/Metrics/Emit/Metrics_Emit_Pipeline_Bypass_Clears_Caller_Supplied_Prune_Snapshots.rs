//! # Test::Performance::Metrics::Emit::Metrics_Emit_Pipeline_Bypass_Clears_Caller_Supplied_Prune_Snapshots: emit pipeline bypass clears caller-supplied prune snapshots.

/// Emit pipeline bypass clears caller-supplied prune snapshots.
#[test]
fn Metrics_Emit_Pipeline_Bypass_Clears_Caller_Supplied_Prune_Snapshots() {
	use LibraryMaintain::Performance::{Command, Metrics};

	let _Serial = TestSupport::Serial::Fn();

	let Root = Temporary("emit-bypass-prune");

	let _Cache = TestSupport::Environment::Cache::Fn(&Root, true);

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

	let Bypass = LibraryMaintain::Build::Pipeline::Report::Struct {
		Selection: Some(
			LibraryMaintain::Build::Pipeline::Selection::Enum::Regenerate,
		),

		Stages: Vec::new(),

		Passed: true,

		Bypass: true,

		Verification_Prune: Some(Prune.clone()),

		Impact: None,

		Shard_Provenance: None,

		Certificate_Outcomes: None,
	};

	let Emitted = Metrics::Emit::Pipeline::Fn(&Root, &Bypass)
		.expect("emit bypass pipeline");

	assert!(Emitted.Verification_Prune.is_none());

	let Row = Emitted.Pipeline.as_ref().expect("bypass pipeline row");

	assert!(Row.Bypass);

	assert!(Row.Verification_Prune.is_none());

	assert_eq!(
		Metrics::Budget::Value::Fn(&Emitted, "verification.prune-pruned"),
		None
	);

	assert_eq!(
		Metrics::Budget::Value::Fn(&Emitted, "verification.invalidated"),
		None
	);

	let Stored = Metrics::Store::Report::Read(&Root)
		.expect("read metrics")
		.expect("stored metrics");

	assert!(Stored.Verification_Prune.is_none());

	assert!(
		Stored
			.Pipeline
			.as_ref()
			.expect("stored pipeline row")
			.Verification_Prune
			.is_none()
	);

	let Json: serde_json::Value =
		serde_json::from_str(&Metrics::Render::JSON::Fn(&Emitted))
			.expect("bypass json");

	assert!(Json["Verification_Prune"].is_null());

	assert!(Json["Pipeline"]["Verification_Prune"].is_null());

	let Jsonl = Metrics::Render::JSONL::Fn(&Emitted);

	assert!(!Jsonl.contains("\"kind\":\"verification-prune\""));

	assert!(!Jsonl.contains("\"kind\":\"pipeline-verification-prune\""));

	let Text = Command::Report_Text(&Emitted);

	assert!(!Text.contains("  verification-prune: "));

	assert!(!Text.contains("  pipeline-verification-prune: "));

	let Normal = LibraryMaintain::Build::Pipeline::Report::Struct {
		Selection: Some(
			LibraryMaintain::Build::Pipeline::Selection::Enum::Regenerate,
		),

		Stages: Vec::new(),

		Passed: true,

		Bypass: false,

		Verification_Prune: Some(Prune),

		Impact: None,

		Shard_Provenance: None,

		Certificate_Outcomes: None,
	};

	let Normal_Emitted = Metrics::Emit::Pipeline::Fn(&Root, &Normal)
		.expect("emit normal pipeline");

	assert_eq!(
		Normal_Emitted.Verification_Prune.as_ref().map(|Each| Each.Pruned),
		Some(2)
	);

	assert_eq!(
		Normal_Emitted
			.Pipeline
			.as_ref()
			.expect("normal pipeline row")
			.Verification_Prune
			.as_ref()
			.map(|Each| Each.Pruned),
		Some(2)
	);

	let Normal_Jsonl = Metrics::Render::JSONL::Fn(&Normal_Emitted);

	assert!(Normal_Jsonl.contains("\"kind\":\"verification-prune\""));

	assert!(Normal_Jsonl.contains("\"kind\":\"pipeline-verification-prune\""));

	let Normal_Text = Command::Report_Text(&Normal_Emitted);

	assert!(Normal_Text.contains("  verification-prune: "));

	assert!(Normal_Text.contains("  pipeline-verification-prune: "));

	let _ = std::fs::remove_dir_all(&Root);
}

use crate::Support::Temporary::Fn as Temporary;
