//! # Test::Watch::Report::WatchPruneLeavesOwnedNamespacesToTheirOwnPasses: watch prune leaves owned namespaces to their own passes.

/// Watch prune leaves owned namespaces to their own passes.
#[test]
fn WatchPruneLeavesOwnedNamespacesToTheirOwnPasses() {
	let _Serial = TestSupport::Serial::Fn();

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	let Temp = Temp_Root("prune-owned");

	let _Cache = TestSupport::Environment::Cache::Fn(&Temp, true);

	let Manager = Hosted::Stage::Cache::Manager_Of(&Temp);

	for (Namespace, Name) in [
		("maintain-gate", "Corrupt_Gate"),
		("maintain-typescript-validity", "Corrupt_TypeScript"),
		("maintain-validate", "Corrupt_Validate"),
		("maintain-validate-certificate", "Corrupt_Certificate"),
		("maintain-test", "Corrupt_Test"),
	] {
		let Key = Hosted::Cache::Key::Key::Of(
			Namespace,
			Name,
			"producer-corrupt",
			"source-corrupt",
		)
		.expect("corrupt key");

		assert!(
			Manager
				.Write(&Key, &serde_json::json!({"Schema":"corrupt"}))
				.is_ok()
		);
	}

	let Report = LibraryMaintain::Build::Watch::Prune_Verification_Cache::Fn(&Temp);

	assert_eq!(Report.Failed, 0);

	assert_eq!(Report.Corrupt, 1);

	assert!(Report.Namespaces.iter().all(|Each| {
		Each.Namespace != "maintain-gate"
			&& Each.Namespace != "maintain-typescript-validity"
			&& Each.Namespace != "maintain-validate"
			&& Each.Namespace != "maintain-validate-certificate"
	}));

	assert!(
		Report.Namespaces.iter().any(|Each| Each.Namespace == "maintain-test")
	);

	let Remaining = Manager.Entries();

	for (Namespace, Name) in [
		("maintain-gate", "Corrupt_Gate"),
		("maintain-typescript-validity", "Corrupt_TypeScript"),
		("maintain-validate", "Corrupt_Validate"),
		("maintain-validate-certificate", "Corrupt_Certificate"),
	] {
		assert!(
			Remaining.iter().any(|Each| {
				Each.Namespace == Namespace && Each.Name == Name
			})
		);
	}

	assert!(!Remaining.iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == "Corrupt_Test"
	}));

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	let _ = std::fs::remove_dir_all(&Temp);
}

use crate::Support::Temp_Root::Fn as Temp_Root;
