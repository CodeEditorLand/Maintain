//! # Test::Validate::Selection::Shard::shard_selection_selects_only_shard_mapped_checks: Shard selection selects only shard mapped checks.

/// Shard selection selects only shard mapped checks.
#[test]
fn shard_selection_selects_only_shard_mapped_checks() {

	let Request = Select::Request {
		Shards:vec![String::from("Contract")],
		..Select::Request::default()
	};

	let Plan = Select::Build(&Root(), &Request).expect("shard plan");

	assert_eq!(Plan.Mode, Select::Mode::Selected);

	assert_eq!(Names(&Plan.Shards), vec!["Contract"]);

	let Validators = Names(&Plan.Validators);

	assert!(
		Validators.iter().any(|Each| Each == "service-graph"),

		"{Validators:?}"
	);

	assert!(
		Validators.iter().any(|Each| Each == "fact-keys"),

		"{Validators:?}"
	);

	assert!(!Validators.iter().any(|Each| Each == "defines"), "{Validators:?}");

	assert!(
		Validators.len() < LibraryMaintain::Registry::Validators::Fn().len(),

		"shard selection must narrow below the full validator registry"
	);

	assert!(
		Plan.Validators.iter().all(|Each| !Each.Reasons.is_empty()),

		"every selected validator must carry its reasons: {:?}",

		Plan.Validators
	);

	assert!(
		Plan.Validators.iter().any(|Each| {
			Each.Name == "service-graph"
				&& Each.Reasons.iter().any(|Reason| {
					Reason.contains("knowledge shard Contract")
				})
		}),

		"shard mapping must explain service-graph: {:?}",

		Plan.Validators
	);

	let Derived = Select::Request {
		Shards:vec![String::from("Derived")],
		..Select::Request::default()
	};

	let Derived_Plan =
		Select::Build(&Root(), &Derived).expect("derived shard plan");

	assert_eq!(Names(&Derived_Plan.Shards), vec!["Derived"]);

	assert!(
		Names(&Derived_Plan.Validators)
			.iter()
			.any(|Each| Each == "knowledge-dce"),

		"{:?}",

		Derived_Plan.Validators
	);

	assert!(
		Names(&Derived_Plan.Gates)
			.iter()
			.any(|Each| Each == "DecisionPolicyCheck"),

		"{:?}",

		Derived_Plan.Gates
	);
}

use LibraryMaintain::Validate::Select;

use crate::Support::Core::Root::Fn as Root;
use crate::Support::Selection::Names::Fn as Names;
