//! # Test::VerifyCacheGc::Bypass::Bypass_Scope_Inherit_Disables_Probe_And_Record_On_Pool_Workers: Bypass_Scope::Inherit disables probe and record on pool workers.

/// Bypass_Scope::Inherit disables probe and record on pool workers.
#[test]
fn Bypass_Scope_Inherit_Disables_Probe_And_Record_On_Pool_Workers() {
	let _Serial = Serial::Fn();

	let Temp = Temp("bypass-inherit-pool-ledger");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Stage = Incremental::Stage_Validate;

	let Namespace = Incremental::Namespace_For_Stage(Stage);

	let Identity =
		Identity(&Namespace, Stage, "Pool_Bypass_Row", "gen-pool-bypass");

	assert!(Incremental::Record(Root, &Identity, Stage, "Pool_Bypass_Row",));

	let Outer = Incremental::Bypass_Active();

	assert!(!Outer);

	let Normal = ::Runtime::Pool::Ordered::Fn::Fn(&[0usize, 1], |Index| {
		let _Guard = Incremental::Bypass_Scope::Inherit(Outer);

		let Name = format!("Pool_Normal_Recorded_{Index}");

		(
			Incremental::Probe(Root, &Identity, Stage, "Pool_Bypass_Row")
				.Is_Hit(),
			Incremental::Record(Root, &Identity, Stage, &Name),
		)
	})
	.expect("normal bypass ledger pool");

	assert_eq!(Normal, vec![(true, true), (true, true)]);

	assert!(
		Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Pool_Normal_Recorded_0")
	);

	assert!(
		Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Pool_Normal_Recorded_1")
	);

	{
		let _Bypass = Incremental::Bypass_Scope::Enter();

		let Outer = Incremental::Bypass_Active();

		assert!(Outer);

		let Workers = ::Runtime::Pool::Ordered::Fn::Fn(&[0usize, 1], |Index| {
			let _Guard = Incremental::Bypass_Scope::Inherit(Outer);

			let Name = format!("Pool_Bypass_Recorded_{Index}");

			(
				Incremental::Bypass_Active(),
				Incremental::Probe(Root, &Identity, Stage, "Pool_Bypass_Row")
					.Is_Hit(),
				Incremental::Record(Root, &Identity, Stage, &Name),
			)
		})
		.expect("bypass ledger pool");

		assert_eq!(Workers, vec![(true, false, false), (true, false, false)]);
	}

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Pool_Bypass_Recorded_0")
	);

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Pool_Bypass_Recorded_1")
	);

	assert!(
		Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Pool_Bypass_Row")
	);
}

use LibraryMaintain::Validate::Incremental;
use TestSupport::{Environment, Serial};

use crate::Support::Identity::Fn as Identity;
use crate::Support::Names::Fn as Names;
use crate::Support::Temp::Fn as Temp;
