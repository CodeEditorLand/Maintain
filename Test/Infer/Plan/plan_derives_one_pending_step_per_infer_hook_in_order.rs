//! # Test::Infer::Plan::plan_derives_one_pending_step_per_infer_hook_in_order: assert the plan holds one pending digest step per non-retire infer hook in port order

/// Assert the plan holds one pending digest step per non-retire infer hook
/// in port order.
#[test]
fn Plan_Derives_One_Pending_Step_Per_Infer_Hook_In_Order() {
	let Steps = crate::Support::Planned::Fn();

	assert_eq!(
		Steps.iter().map(|Each| Each.ID.as_str()).collect::<Vec<_>>(),
		vec![
			"Procedure/Infer/scan",
			"Procedure/Infer/parse",
			"Procedure/Infer/extract",
			"Procedure/Infer/lower",
			"Procedure/Infer/project",
			"Procedure/Infer/verify",
			"Procedure/Infer/settle",
		],
		"the plan has one step per non-retire infer hook, in port order"
	);

	for Step in &Steps {
		assert_eq!(Step.Procedure, "Procedure/Infer");

		assert_eq!(Step.Outcome, "Pending");

		assert_eq!(Step.Digest.len(), 64);
	}
}

use LibraryMaintain::Build::Driver::Infer;
