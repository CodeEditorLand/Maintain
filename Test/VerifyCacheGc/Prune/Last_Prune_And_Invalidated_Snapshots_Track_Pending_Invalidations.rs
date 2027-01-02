//! # Test::VerifyCacheGc::Prune::Last_Prune_And_Invalidated_Snapshots_Track_Pending_Invalidations: last-prune and invalidated snapshots track pending invalidations.

/// Last-prune and invalidated snapshots track pending invalidations.
#[test]
fn Last_Prune_And_Invalidated_Snapshots_Track_Pending_Invalidations() {
	let _Serial = Serial::Fn();

	let Temp = Temp("snapshots");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	assert!(Incremental::Last_Prune().is_none());

	assert_eq!(Incremental::Last_Invalidated(), 0);

	assert!(Pass(Root, Incremental::Stage_Validate, "Snapshot_A", "gen-a"));

	assert!(Pass(Root, Incremental::Stage_Validate, "Snapshot_B", "gen-b"));

	assert!(Incremental::Last_Prune().is_none());

	assert_eq!(
		Incremental::Invalidate(
			Root,
			Incremental::Stage_Validate,
			"Snapshot_A"
		),
		1
	);

	assert_eq!(Incremental::Last_Invalidated(), 1);

	assert!(Incremental::Last_Prune().is_none());

	let Keep = vec![String::from("Snapshot_B")];

	let Report =
		Incremental::Prune(Root, Incremental::Stage_Validate, Some(&Keep), 64);

	assert_eq!(Report.Invalidated, 1);

	assert_eq!(Incremental::Last_Invalidated(), 0);

	assert_eq!(Incremental::Last_Prune().expect("last prune"), Report);

	assert_eq!(
		Incremental::Invalidate_Cross_Owner(
			Root,
			&[String::from("Element/Common/Source/A.ts")],
		),
		0
	);

	assert_eq!(Incremental::Last_Invalidated(), 0);

	assert_eq!(
		Incremental::Last_Prune().expect("last prune unchanged"),
		Report
	);

	assert!(
		Incremental::Invalidate_Cross_Owner(
			Root,
			&[String::from(
				"Element/Maintain/Configuration/Source/Registry.rs"
			)],
		) >= 1
	);

	assert_eq!(Incremental::Last_Invalidated(), 1);

	let After = Incremental::Prune(Root, Incremental::Stage_Validate, None, 64);

	assert_eq!(After.Invalidated, 1);

	assert_eq!(Incremental::Last_Invalidated(), 0);

	assert_eq!(Incremental::Last_Prune().expect("last prune updated"), After);

	assert!(Pass(Root, Incremental::Stage_Validate, "Snapshot_C", "gen-c"));

	assert_eq!(
		Incremental::Invalidate(
			Root,
			Incremental::Stage_Validate,
			"Snapshot_C"
		),
		1
	);

	assert_eq!(Incremental::Last_Invalidated(), 1);

	Incremental::Clear_Last_Prune();

	assert!(Incremental::Last_Prune().is_none());

	assert_eq!(Incremental::Last_Invalidated(), 1);

	Incremental::Reset_Prune_State();

	assert!(Incremental::Last_Prune().is_none());

	assert_eq!(Incremental::Last_Invalidated(), 0);
}

use LibraryMaintain::Validate::Incremental;
use TestSupport::{Environment, Serial};

use crate::Support::Pass::Fn as Pass;
use crate::Support::Temp::Fn as Temp;
