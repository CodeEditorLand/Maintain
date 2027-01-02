//! # Test::Watch::Plan::ChangedFilesMapToOnlyAffectedStagesShardsAndChecks: changed files map to only affected stages, shards and checks while unchanged or unmapped batches fall back.

/// Changed files map to only affected stages, shards and checks while unchanged or unmapped batches fall back.
#[test]
fn ChangedFilesMapToOnlyAffectedStagesShardsAndChecks() {
	let Root = Repo_Root();

	let Unchanged = Map(&Root, &Batch::default()).expect("unchanged plan");

	assert!(Unchanged.Is_Unchanged());

	assert!(Unchanged.Stages.is_empty());

	assert!(Unchanged.Shard_Names().is_empty());

	let Order_Plan = Map(
		&Root,
		&Batch::From_Paths(
			&Root,
			&[String::from(
				"Element/Maintain/Configuration/Source/Build/Order.rs",
			)],
		),
	)
	.expect("order plan");

	assert!(!Order_Plan.Full_Fallback);

	assert_eq!(
		Order_Plan.Verification.Mode,
		LibraryMaintain::Validate::Select::Mode::Selected
	);

	let Order_IDs = Order_Plan.Stage_IDs();

	assert!(Order_IDs.iter().any(|Each| Each == "order-check"));

	assert!(Order_IDs.iter().any(|Each| Each == "gate"));

	assert!(!Order_IDs.iter().any(|Each| Each == "rest-inspect-fact"));

	let Gate_Plan = Gate_Plan(&Root);

	assert_eq!(
		Gate_Plan.Stage_IDs(),
		vec![
			String::from("gate"),
			String::from("implementation"),
			String::from("manual"),
		]
	);

	assert_eq!(
		Gate_Plan.Stage_Keys(),
		vec![
			String::from("gate"),
			String::from("implementation"),
			String::from("manual"),
		]
	);

	let Changed_Store = String::from("Substrate/Store/Source/Derived.rs");

	let Store_Plan =
		Map(&Root, &Batch::From_Paths(&Root, &[Changed_Store.clone()]))
			.expect("store plan");

	assert_eq!(
		Store_Plan.Shard_Names(),
		LibraryMaintain::Validate::Shard::Of_Path(&Changed_Store)
	);

	let Fallback = Map(
		&Root,
		&Batch::From_Paths(&Root, &[String::from("Unknown/Changed.txt")]),
	)
	.expect("fallback plan");

	assert!(Fallback.Full_Fallback);

	assert_eq!(
		Fallback.Stages.len(),
		LibraryMaintain::Build::Pipeline::Stage::Enum::All().len()
	);

	let Selector = LibraryMaintain::Build::Watch::Batch::Struct {
		Paths: vec![String::from("Target/Knowledge.redb#Contract.Service")],

		Offered: 1,

		Dropped: 0,
	};

	let Fact_Plan = Map(&Root, &Selector).expect("fact family plan");

	assert!(Fact_Plan.Fact_Families.iter().any(|Each| Each == "Service"));

	assert!(!Fact_Plan.Shard_Names().is_empty());

	assert_eq!(
		Fallback.Verification.Mode,
		LibraryMaintain::Validate::Select::Mode::Full_Fallback
	);
}

use LibraryMaintain::Build::Watch::{Batch::Struct as Batch, Map::Fn as Map};

use crate::Support::Gate_Plan::Fn as Gate_Plan;
use crate::Support::Repo_Root::Fn as Repo_Root;
