//! # Test::TestImpact::Selection::Test_Impact_Plan_Print_Impact_Owner_Lines_Include_Closure_Owners: Plan print impact-owner lines include closure owners.

/// Plan print impact-owner lines include closure owners.
#[test]
fn Test_Impact_Plan_Print_Impact_Owner_Lines_Include_Closure_Owners() {
	let mut Impact = LibraryMaintain::Validate::Impact::Closure::Empty(
		LibraryMaintain::Validate::Select::Mode::Full,
	);

	Impact.Owners.push(String::from("Element/Maintain"));

	let Plan = Plan {
		Mode: Mode::Selected,

		Changed: Vec::new(),

		Unmapped: Vec::new(),

		Suites: Vec::new(),

		Notes: Vec::new(),

		Impact,
	};

	assert_eq!(
		Plan.Impact_Owner_Lines(),
		vec![String::from("TEST-IMPACT  impact-owner Element/Maintain")]
	);

	let Json = Plan.To_JSON();

	assert_eq!(Json["impact"]["owners"][0], "Element/Maintain");
}

use LibraryMaintain::Test::Impact::{Mode, Plan};
