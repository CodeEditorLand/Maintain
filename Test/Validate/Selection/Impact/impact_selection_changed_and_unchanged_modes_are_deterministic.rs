//! # Test::Validate::Selection::Impact::impact_selection_changed_and_unchanged_modes_are_deterministic: Impact selection changed and unchanged modes are deterministic.

/// Impact selection changed and unchanged modes are deterministic.
#[test]
fn impact_selection_changed_and_unchanged_modes_are_deterministic() {

	let Request =
		Select::Request { Changed:true, ..Select::Request::default() };

	let Unchanged = Select::Build_With_Changed(&Root(), &Request, Vec::new())
		.expect("unchanged plan");

	assert_eq!(Unchanged.Mode, Select::Mode::Unchanged);

	assert!(Unchanged.Validators.is_empty());

	assert!(Unchanged.Gates.is_empty());

	let Changed = Select::Build_With_Changed(
		&Root(),

		&Request,

		vec![String::from(
			"Element/Maintain/Configuration/Source/Validate/Check/Silent_Failure.rs",
		)],
	)
	.expect("changed plan");

	assert_eq!(Changed.Mode, Select::Mode::Selected);

	assert!(
		Changed.Validators.iter().any(|Each| Each.Name == "silent-failure"),

		"{:?}",

		Changed.Validators
	);

	assert!(Changed.Validators.iter().all(|Each| !Each.Reasons.is_empty()));
}

use LibraryMaintain::Validate::Select;

use crate::Support::Core::Root::Fn as Root;
