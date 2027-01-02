//! # Test::Substitute::Plan::plan_derives_one_pending_step_per_substitute_hook_in_order: assert the plan derives one `Pending` step per non-retire substitute hook in port order

/// Assert the plan derives one `Pending` step per non-retire substitute hook
/// in port order.
#[test]
fn Plan_Derives_One_Pending_Step_Per_Substitute_Hook_In_Order() {
	let Steps = crate::Support::Planned::Fn();

	assert_eq!(
		Steps.iter().map(|Each| Each.ID.as_str()).collect::<Vec<_>>(),
		vec![
			"Procedure/Substitute/resolve",
			"Procedure/Substitute/contract",
			"Procedure/Substitute/lower",
			"Procedure/Substitute/wire",
			"Procedure/Substitute/verify",
			"Procedure/Substitute/settle",
		],
		"the plan has one step per non-retire substitute hook, in port order"
	);

	for Step in &Steps {
		assert_eq!(Step.Procedure, "Procedure/Substitute");

		assert_eq!(Step.Outcome, "Pending");
	}
}

use LibraryMaintain::Build::Driver::Substitute;
