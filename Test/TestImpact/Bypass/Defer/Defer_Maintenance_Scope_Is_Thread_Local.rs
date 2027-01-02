//! # Test::TestImpact::Bypass::Defer::Defer_Maintenance_Scope_Is_Thread_Local: Defer maintenance scope is thread local.

/// Defer maintenance scope is thread local.
#[test]
fn Defer_Maintenance_Scope_Is_Thread_Local() {
	let _Serial = Serial::Fn();

	assert!(!LibraryMaintain::Test::Cache::Maintenance_Deferred());

	let Outer = LibraryMaintain::Test::Cache::Defer_Maintenance_Scope::Enter();

	assert!(LibraryMaintain::Test::Cache::Maintenance_Deferred());

	let Seen = std::thread::spawn(|| {
		LibraryMaintain::Test::Cache::Maintenance_Deferred()
	})
	.join();

	assert_eq!(Seen.ok(), Some(false));

	assert!(LibraryMaintain::Test::Cache::Maintenance_Deferred());

	drop(Outer);

	assert!(!LibraryMaintain::Test::Cache::Maintenance_Deferred());
}

use TestSupport::Serial;
