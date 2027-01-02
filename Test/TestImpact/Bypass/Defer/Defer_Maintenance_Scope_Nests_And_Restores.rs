//! # Test::TestImpact::Bypass::Defer::Defer_Maintenance_Scope_Nests_And_Restores: Defer maintenance scope nests and restores.

/// Defer maintenance scope nests and restores.
#[test]
fn Defer_Maintenance_Scope_Nests_And_Restores() {
	let _Serial = Serial::Fn();

	assert!(!LibraryMaintain::Test::Cache::Maintenance_Deferred());

	{
		let _Outer =
			LibraryMaintain::Test::Cache::Defer_Maintenance_Scope::Enter();

		assert!(LibraryMaintain::Test::Cache::Maintenance_Deferred());

		{
			let _Inner =
				LibraryMaintain::Test::Cache::Defer_Maintenance_Scope::Enter();

			assert!(LibraryMaintain::Test::Cache::Maintenance_Deferred());
		}

		assert!(LibraryMaintain::Test::Cache::Maintenance_Deferred());
	}

	assert!(!LibraryMaintain::Test::Cache::Maintenance_Deferred());
}

use TestSupport::Serial;
