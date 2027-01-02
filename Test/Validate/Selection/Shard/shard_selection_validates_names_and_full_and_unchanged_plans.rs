//! # Test::Validate::Selection::Shard::shard_selection_validates_names_and_full_and_unchanged_plans: Shard selection validates names and full and unchanged plans.

/// Shard selection validates names and full and unchanged plans.
#[test]
fn shard_selection_validates_names_and_full_and_unchanged_plans() {

	let Unknown = Select::Request {
		Shards:vec![String::from("Missing")],
		..Select::Request::default()
	};

	let Error = Select::Build(&Root(), &Unknown)
		.expect_err("unknown shard must be refused");

	assert!(Error.contains("unknown knowledge shard"), "{Error}");

	let Full =
		Select::Build(&Root(), &Select::Request::default()).expect("full plan");

	assert_eq!(Names(&Full.Shards), LibraryMaintain::Validate::Shard::Names());

	assert!(Full.Shards.iter().all(|Each| !Each.Reasons.is_empty()));

	let Unchanged = Select::Build_With_Changed(
		&Root(),

		&Select::Request { Changed:true, ..Select::Request::default() },

		Vec::new(),
	)
	.expect("unchanged plan");

	assert_eq!(Unchanged.Mode, Select::Mode::Unchanged);

	assert!(Unchanged.Shards.is_empty());
}

use LibraryMaintain::Validate::Select;

use crate::Support::Core::Root::Fn as Root;
use crate::Support::Selection::Names::Fn as Names;
