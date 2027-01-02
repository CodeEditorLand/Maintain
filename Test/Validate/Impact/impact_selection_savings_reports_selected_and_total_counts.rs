//! # Test::Validate::Impact::impact_selection_savings_reports_selected_and_total_counts: Impact selection savings reports selected and total counts.

/// Impact selection savings reports selected and total counts.
#[test]
fn impact_selection_savings_reports_selected_and_total_counts() {

	let Request = Select::Request {
		Affected:vec![String::from(
			"Element/Maintain/Configuration/Source/Validate/Check/Silent_Failure.rs",
		)],
		..Select::Request::default()
	};

	let Plan = Select::Build(&Root(), &Request).expect("plan");

	let Savings = Plan.Savings_JSON();

	assert_eq!(Savings["mode"], "selected");

	assert_eq!(
		Savings["validators"]["total"].as_u64().unwrap() as usize,

		LibraryMaintain::Registry::Validators::Fn().len()
	);

	assert!(
		(Savings["validators"]["selected"].as_u64().unwrap() as usize)
			< LibraryMaintain::Registry::Validators::Fn().len()
	);

	assert_eq!(
		Savings["gates"]["total"].as_u64().unwrap() as usize,

		LibraryMaintain::Gate::Checks::All().len()
			+ LibraryMaintain::Registry::Derivation::Gates::Fn().len()
	);

	let Full = Select::Build(&Root(), &Select::Request::default())
		.expect("full plan");

	let Full_Savings = Full.Savings_JSON();

	assert_eq!(Full_Savings["mode"], "full");

	assert_eq!(
		Full_Savings["validators"]["selected"],

		Full_Savings["validators"]["total"]
	);

	assert_eq!(
		Full_Savings["gates"]["selected"],

		Full_Savings["gates"]["total"]
	);

	assert_eq!(Full_Savings["rows"]["selected"], Full_Savings["rows"]["total"]);
}

use LibraryMaintain::Validate::Select;

use crate::Support::Core::Root::Fn as Root;
