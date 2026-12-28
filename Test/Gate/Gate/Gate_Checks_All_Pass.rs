//! # Test::Gate::Gate::Gate_Checks_All_Pass: Assert the gate reports a non-empty outcome list and every outcome passed.

/// Assert the gate reports a non-empty outcome list and every outcome passed.
#[test]
fn Fn() {

	let Outcomes = Gate::Fn();

	assert!(!Outcomes.is_empty());

	for Each in &Outcomes {
		assert!(Each.Passed, "gate {} failed: {}", Each.Name, Each.Detail);
	}

	for Name in
		["MountainEffectClaimsCheck", "TrackModelCheck", "TypeScriptValidity"]
	{
		assert!(
			Outcomes.iter().any(|Each| Each.Name == Name),

			"gate {Name} is not wired into Gate::Fn"
		);
	}
}

use LibraryMaintain::Gate;
