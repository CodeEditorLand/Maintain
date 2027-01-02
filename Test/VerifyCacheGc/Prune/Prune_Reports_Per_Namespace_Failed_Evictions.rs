//! # Test::VerifyCacheGc::Prune::Prune_Reports_Per_Namespace_Failed_Evictions: prune reports per-namespace failed evictions for leased rows.

/// Prune reports per-namespace failed evictions for leased rows.
#[test]
fn Prune_Reports_Per_Namespace_Failed_Evictions() {
	let _Serial = Serial::Fn();

	let Temp = Temp("failed-metrics");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	assert!(Pass(
		Root,
		Incremental::Stage_Validate,
		"Leased_Row",
		"gen-leased"
	));

	assert!(Pass(
		Root,
		Incremental::Stage_Validate,
		"Removable_Row",
		"gen-removable"
	));

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Leased_Entry = Manager
		.Entries()
		.into_iter()
		.find(|Each| {
			Each.Namespace == "maintain-validate" && Each.Name == "Leased_Row"
		})
		.expect("leased entry");

	let Leased_Key = Leased_Entry.Key().expect("leased key");

	let Lease = Manager.Lease(&Leased_Key).expect("lease guard");

	let Keep = vec![String::from("Keep_Only")];

	Hosted::Stage::Reset();

	let Report =
		Incremental::Prune(Root, Incremental::Stage_Validate, Some(&Keep), 64);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Pruned, 2);

	assert_eq!(Report.Failed, 1);

	assert_eq!(Report.Kept + Report.Pruned + Report.Corrupt, Report.Scanned);

	assert_eq!(
		Report.Failed,
		Report.Namespaces.iter().map(|Each| Each.Failed).sum::<u64>()
	);

	assert!(Report.Failed <= Report.Pruned + Report.Corrupt);

	assert!(Hosted::Stage::Read().iter().any(|Each| {
		Each.Stage == "Maintain.Verify.CachePrune"
			&& !Each.Success
			&& Each.Changed
	}));

	let Namespace_Row = Report
		.Namespaces
		.iter()
		.find(|Each| Each.Namespace == "maintain-validate")
		.expect("namespace row");

	assert_eq!(Namespace_Row.Scanned, 2);

	assert_eq!(Namespace_Row.Pruned, 2);

	assert_eq!(Namespace_Row.Failed, 1);

	assert!(Report.To_JSON()["namespaces"].as_array().is_some_and(|Rows| {
		Rows.iter().any(|Row| {
			Row["namespace"] == "maintain-validate" && Row["failed"] == 1
		})
	}));

	assert!(
		Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Leased_Row")
	);

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Removable_Row")
	);

	drop(Lease);

	let Retry =
		Incremental::Prune(Root, Incremental::Stage_Validate, Some(&Keep), 64);

	assert_eq!(Retry.Failed, 0);

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Leased_Row")
	);
}

use LibraryMaintain::Validate::Incremental;
use TestSupport::{Environment, Serial};

use crate::Support::Names::Fn as Names;
use crate::Support::Pass::Fn as Pass;
use crate::Support::Temp::Fn as Temp;
