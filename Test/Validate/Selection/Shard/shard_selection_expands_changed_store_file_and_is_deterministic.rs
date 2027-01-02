//! # Test::Validate::Selection::Shard::shard_selection_expands_changed_store_file_and_is_deterministic: Shard selection expands changed store file and is deterministic.

/// Shard selection expands changed store file and is deterministic.
#[test]
fn shard_selection_expands_changed_store_file_and_is_deterministic() {

	let Request =
		Select::Request { Changed:true, ..Select::Request::default() };

	let Plan = Select::Build_With_Changed(
		&Root(),

		&Request,

		vec![String::from(
			"Substrate/Store/Source/Contract/Service/Service.rs",
		)],
	)
	.expect("changed store file plan");

	assert_eq!(Plan.Mode, Select::Mode::Selected);

	assert!(Plan.Unmapped.is_empty(), "{:?}", Plan.Unmapped);

	assert_eq!(Names(&Plan.Shards), vec!["Contract"]);

	assert!(
		Names(&Plan.Validators).iter().any(|Each| Each == "service-graph"),

		"{:?}",

		Plan.Validators
	);

	assert!(
		Plan.Shards.iter().all(|Each| {
			Each.Reasons.iter().any(|Reason| {
				Reason.contains("affects knowledge shard Contract")
			})
		}),

		"{:?}",

		Plan.Shards
	);

	let Forward = Select::Request {
		Shards:vec![String::from("Contract"), String::from("Upstream")],
		..Select::Request::default()
	};

	let Reverse = Select::Request {
		Shards:vec![String::from("Upstream"), String::from("Contract")],
		..Select::Request::default()
	};

	let First = Select::Build(&Root(), &Forward).expect("forward shard plan");

	let Second = Select::Build(&Root(), &Reverse).expect("reverse shard plan");

	assert_eq!(
		First.To_JSON(),

		Second.To_JSON(),

		"shard selection must be order independent"
	);

	assert_eq!(Names(&First.Shards), vec!["Contract", "Upstream"]);

	let Selected = Names(&First.Validators);

	let Order:Vec<String> = LibraryMaintain::Registry::Validators::Fn()
		.iter()
		.map(|Each| Each.Name.to_string())
		.filter(|Each| Selected.contains(Each))
		.collect();

	assert_eq!(
		Selected, Order,

		"validators stay in registry order regardless of shard request order"
	);
}

use LibraryMaintain::Validate::Select;

use crate::Support::Core::Root::Fn as Root;
use crate::Support::Selection::Names::Fn as Names;
