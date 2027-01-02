//! # Test::VerifyCacheGc::Invalidate::Invalidate_Hooks_Respect_Leases_And_Count_Pending_On_Removal: invalidate hooks respect leases and count pending invalidations only on removed rows.

/// Invalidate hooks respect leases and count pending invalidations only on removed rows.
#[test]
fn Invalidate_Hooks_Respect_Leases_And_Count_Pending_On_Removal() {
	let _Serial = Serial::Fn();

	let Temp = Temp("invalidate-leases");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	assert!(Pass(Root, Incremental::Stage_Validate, "Lease_A", "gen-lease"));

	assert!(Pass(Root, Incremental::Stage_Validate, "Lease_B", "gen-lease"));

	assert!(Pass(Root, Incremental::Stage_Validate, "Lease_C", "gen-lease"));

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Entry = Manager
		.Entries()
		.into_iter()
		.find(|Entry| {
			Entry.Namespace == "maintain-validate" && Entry.Name == "Lease_A"
		})
		.expect("Lease_A entry");

	let Key = Entry.Key().expect("Lease_A key");

	let Lease = Manager.Lease(&Key).expect("Lease_A slot lease");

	assert_eq!(
		Incremental::Invalidate(Root, Incremental::Stage_Validate, "Lease_A"),
		0
	);

	assert_eq!(Incremental::Last_Invalidated(), 0);

	assert!(
		Names(Root, "maintain-validate").iter().any(|Each| Each == "Lease_A")
	);

	assert_eq!(
		Incremental::Invalidate_Stage(Root, Incremental::Stage_Validate),
		2
	);

	assert_eq!(Incremental::Last_Invalidated(), 2);

	assert_eq!(Names(Root, "maintain-validate"), vec![String::from("Lease_A")]);

	assert_eq!(
		Incremental::Invalidate_Generator(
			Root,
			Incremental::Stage_Validate,
			"Lease_A",
			"gen-stale",
		),
		0
	);

	assert_eq!(Incremental::Last_Invalidated(), 2);

	assert!(
		Names(Root, "maintain-validate").iter().any(|Each| Each == "Lease_A")
	);

	drop(Lease);

	assert_eq!(
		Incremental::Invalidate(Root, Incremental::Stage_Validate, "Lease_A"),
		1
	);

	assert_eq!(Incremental::Last_Invalidated(), 3);

	assert!(Names(Root, "maintain-validate").is_empty());

	let Pruned = Incremental::Prune(Root, "", None, 64);

	assert_eq!(Pruned.Invalidated, 3);

	assert_eq!(Incremental::Last_Invalidated(), 0);
}

use LibraryMaintain::Validate::Incremental;
use TestSupport::{Environment, Serial};

use crate::Support::Names::Fn as Names;
use crate::Support::Pass::Fn as Pass;
use crate::Support::Temp::Fn as Temp;
