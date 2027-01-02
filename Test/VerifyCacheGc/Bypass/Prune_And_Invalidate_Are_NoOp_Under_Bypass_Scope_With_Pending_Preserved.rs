//! # Test::VerifyCacheGc::Bypass::Prune_And_Invalidate_Are_NoOp_Under_Bypass_Scope_With_Pending_Preserved: prune and invalidate are no-ops under the bypass scope while pending invalidations stay preserved.

/// Prune and invalidate are no-ops under the bypass scope while pending invalidations stay preserved.
#[test]
fn Prune_And_Invalidate_Are_NoOp_Under_Bypass_Scope_With_Pending_Preserved() {
	let _Serial = Serial::Fn();

	let Temp = Temp("bypass-maintenance");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	Hosted::Stage::Reset();

	assert!(Pass(Root, Incremental::Stage_Validate, "Bypass_Keep", "gen-1"));

	assert!(Pass(
		Root,
		Incremental::Stage_Validate,
		"Bypass_Invalidated",
		"gen-2"
	));

	assert!(Pass(Root, "Maintain.Test", "Bypass_Test", "gen-t"));

	let Seeded =
		Incremental::Prune(Root, Incremental::Stage_Validate, None, 64);

	assert_eq!(Incremental::Last_Prune().expect("seeded prune"), Seeded);

	assert_eq!(
		Incremental::Invalidate(
			Root,
			Incremental::Stage_Validate,
			"Bypass_Invalidated"
		),
		1
	);

	assert_eq!(Incremental::Last_Invalidated(), 1);

	assert!(Incremental::Last_Prune().is_some());

	Hosted::Stage::Reset();

	{
		let _Bypass = Incremental::Bypass_Scope::Enter();

		assert!(Incremental::Bypass_Active());

		assert_eq!(
			Incremental::Prune(Root, Incremental::Stage_Validate, None, 64),
			Incremental::Prune_Report::default()
		);

		assert!(Incremental::Last_Prune().is_none());

		assert_eq!(Incremental::Last_Invalidated(), 1);

		assert_eq!(
			Incremental::Invalidate(
				Root,
				Incremental::Stage_Validate,
				"Bypass_Keep"
			),
			0
		);

		assert_eq!(
			Incremental::Invalidate_Generator(
				Root,
				Incremental::Stage_Validate,
				"Bypass_Keep",
				"different-generator",
			),
			0
		);

		assert_eq!(
			Incremental::Invalidate_Stage(Root, Incremental::Stage_Validate),
			0
		);

		assert_eq!(
			Incremental::Invalidate_Cross_Owner(
				Root,
				&[String::from(
					"Element/Maintain/Configuration/Source/Registry.rs"
				)],
			),
			0
		);

		assert_eq!(Incremental::Last_Invalidated(), 1);

		assert!(Incremental::Last_Prune().is_none());

		assert!(
			Names(Root, "maintain-validate")
				.iter()
				.any(|Each| Each == "Bypass_Keep")
		);

		assert!(
			Names(Root, "maintain-test")
				.iter()
				.any(|Each| Each == "Bypass_Test")
		);

		assert!(
			!Hosted::Stage::Read()
				.iter()
				.any(|Each| Each.Stage == "Maintain.Verify.CachePrune")
		);
	}

	assert!(!Incremental::Bypass_Active());

	let After = Incremental::Prune(Root, "", None, 64);

	assert_eq!(After.Invalidated, 1);

	assert_eq!(Incremental::Last_Invalidated(), 0);

	assert_eq!(Incremental::Last_Prune().expect("after bypass prune"), After);

	assert!(
		Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Bypass_Keep")
	);

	assert!(
		Names(Root, "maintain-test").iter().any(|Each| Each == "Bypass_Test")
	);

	assert!(
		Hosted::Stage::Read()
			.iter()
			.any(|Each| Each.Stage == "Maintain.Verify.CachePrune")
	);
}

use LibraryMaintain::Validate::Incremental;
use TestSupport::{Environment, Serial};

use crate::Support::Names::Fn as Names;
use crate::Support::Pass::Fn as Pass;
use crate::Support::Temp::Fn as Temp;
