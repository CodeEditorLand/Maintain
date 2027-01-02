//! # Test::TestImpact::Bypass::Emit::Emit_Pipeline_Bypass_Clears_Caller_Supplied_Prune_In_Top_Level_And_Row: Emit pipeline bypass clears the caller-supplied prune in top level and row.

/// Emit pipeline bypass clears the caller-supplied prune in top level and row.
#[test]
fn Emit_Pipeline_Bypass_Clears_Caller_Supplied_Prune_In_Top_Level_And_Row() {
	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("pipeline-bypass-prune");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/A.ts",
		"Element/Common/Source/A.ts",
	);

	Scratch::Write::Fn(
		Root,
		"Element/Common/Source/A.ts",
		"export const a = 1;\n",
	);

	assert!(Impact::Record(Root, &Suite, false));

	let Pruned = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	let Bypass_Pipeline = LibraryMaintain::Build::Pipeline::Report {
		Selection: Some(
			LibraryMaintain::Build::Pipeline::Selection::Regenerate,
		),

		Stages: Vec::new(),

		Passed: true,

		Bypass: true,

		Verification_Prune: Some(Pruned.clone()),

		Impact: None,

		Shard_Provenance: None,

		Certificate_Outcomes: None,
	};

	let Bypass = LibraryMaintain::Performance::Metrics::Emit::Pipeline::Fn(
		Root,
		&Bypass_Pipeline,
	)
	.expect("emit bypass pipeline");

	assert!(Bypass.Verification_Prune.is_none());

	assert!(Bypass.Package_Prune.is_none());

	assert!(
		Bypass
			.Pipeline
			.as_ref()
			.expect("bypass pipeline row")
			.Verification_Prune
			.is_none()
	);

	let Normal_Pipeline = LibraryMaintain::Build::Pipeline::Report {
		Bypass: false,

		..Bypass_Pipeline
	};

	let Normal = LibraryMaintain::Performance::Metrics::Emit::Pipeline::Fn(
		Root,
		&Normal_Pipeline,
	)
	.expect("emit normal pipeline");

	assert_eq!(Normal.Verification_Prune.as_ref(), Some(&Pruned));

	assert_eq!(
		Normal
			.Pipeline
			.as_ref()
			.expect("normal pipeline row")
			.Verification_Prune
			.as_ref(),
		Some(&Pruned)
	);

	Incremental::Reset_Prune_State();
}

use LibraryMaintain::Test::Impact::{self, Suite};
use LibraryMaintain::Validate::Incremental;

use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
use crate::Support::TypeScript_Suite::Fn as TypeScript_Suite;
