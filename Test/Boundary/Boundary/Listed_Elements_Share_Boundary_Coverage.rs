//! # Test::Boundary::Boundary::Listed_Elements_Share_Boundary_Coverage: The sixteen workspace Elements are audited and the listed Elements share boundary coverage.

/// The sixteen workspace Elements are audited and the listed Elements share
/// boundary coverage.
#[test]
fn Listed_Elements_Share_Boundary_Coverage() {
	let Root = crate::Support::Land_Root::Fn();

	let Summaries = Boundary::Elements::Fn(&Root).expect("elements audit");

	assert_eq!(
		Summaries.len(),
		Hosted::Workspace::Element_Directories(&Root).len(),
		"every workspace Element is audited"
	);

	assert!(
		!Summaries.iter().any(|Each| Each.Name == "Water"),
		"excluded Element/Water research assets must not be audited"
	);

	for Name in [
		"Air", "Cache", "Common", "Echo", "Exchange", "Grove", "Mist", "Rest",
		"SideCar", "Sky", "Vine", "Wind", "Worker",
	] {
		let Each = Summaries
			.iter()
			.find(|Each| Each.Name == Name)
			.unwrap_or_else(|| panic!("missing Element {Name}"));

		assert!(Each.Passed(), "{}", Each.Detail());
	}
}

use ::Boundary;
