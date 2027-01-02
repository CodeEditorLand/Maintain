//! # Test::VerifyCacheGc::Prune::Prune_Per_Namespace_Failed_Accounting_Sums_Across_Namespaces: prune per-namespace failed accounting sums across namespaces.

/// Prune per-namespace failed accounting sums across namespaces.
#[test]
fn Prune_Per_Namespace_Failed_Accounting_Sums_Across_Namespaces() {
	let _Serial = Serial::Fn();

	let Temp = Temp("multi-namespace-failed");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	assert!(Pass(
		Root,
		Incremental::Stage_Validate,
		"Leased_Validate",
		"gen-v1"
	));

	assert!(Pass(
		Root,
		Incremental::Stage_Validate,
		"Removable_Validate",
		"gen-v2"
	));

	assert!(Pass(Root, "Maintain.Test", "Leased_Test", "gen-t1"));

	assert!(Pass(Root, "Maintain.Test", "Removable_Test", "gen-t2"));

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Leased_Validate = Manager
		.Entries()
		.into_iter()
		.find(|Entry| {
			Entry.Namespace == "maintain-validate"
				&& Entry.Name == "Leased_Validate"
		})
		.expect("leased validate entry");

	let Leased_Validate_Key =
		Leased_Validate.Key().expect("leased validate key");

	let Leased_Test = Manager
		.Entries()
		.into_iter()
		.find(|Entry| {
			Entry.Namespace == "maintain-test" && Entry.Name == "Leased_Test"
		})
		.expect("leased test entry");

	let Leased_Test_Key = Leased_Test.Key().expect("leased test key");

	let Validate_Lease =
		Manager.Lease(&Leased_Validate_Key).expect("validate lease");

	let Test_Lease = Manager.Lease(&Leased_Test_Key).expect("test lease");

	let Keep = vec![String::from("Keep_Only")];

	let Report = Incremental::Prune(Root, "", Some(&Keep), 64);

	assert_eq!(Report.Scanned, 4);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.Pruned, 4);

	assert_eq!(Report.Corrupt, 0);

	assert_eq!(Report.Failed, 2);

	assert_eq!(
		Report.Failed,
		Report.Namespaces.iter().map(|Each| Each.Failed).sum::<u64>()
	);

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-validate"
			&& Each.Scanned == 2
			&& Each.Pruned == 2
			&& Each.Failed == 1
	}));

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Scanned == 2
			&& Each.Pruned == 2
			&& Each.Failed == 1
	}));

	assert!(
		Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Leased_Validate")
	);

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Removable_Validate")
	);

	assert!(
		Names(Root, "maintain-test").iter().any(|Each| Each == "Leased_Test")
	);

	assert!(
		!Names(Root, "maintain-test")
			.iter()
			.any(|Each| Each == "Removable_Test")
	);

	drop(Validate_Lease);

	drop(Test_Lease);

	let Retry = Incremental::Prune(Root, "", Some(&Keep), 64);

	assert_eq!(Retry.Scanned, 2);

	assert_eq!(Retry.Pruned, 2);

	assert_eq!(Retry.Failed, 0);

	assert!(Names(Root, "maintain-validate").is_empty());

	assert!(Names(Root, "maintain-test").is_empty());
}

use LibraryMaintain::Validate::Incremental;
use TestSupport::{Environment, Serial};

use crate::Support::Names::Fn as Names;
use crate::Support::Pass::Fn as Pass;
use crate::Support::Temp::Fn as Temp;
