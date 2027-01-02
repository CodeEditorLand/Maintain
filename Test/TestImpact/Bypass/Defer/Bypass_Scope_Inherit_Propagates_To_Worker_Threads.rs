//! # Test::TestImpact::Bypass::Defer::Bypass_Scope_Inherit_Propagates_To_Worker_Threads: Bypass scope inherit propagates to worker threads.

/// Bypass scope inherit propagates to worker threads.
#[test]
fn Bypass_Scope_Inherit_Propagates_To_Worker_Threads() {
	let _Serial = Serial::Fn();

	assert!(!Incremental::Bypass_Active());

	let Outer = Incremental::Bypass_Scope::Enter();

	assert!(Incremental::Bypass_Active());

	let Seen = std::thread::spawn(|| {
		assert!(!Incremental::Bypass_Active());

		{
			let _Inherited = Incremental::Bypass_Scope::Inherit(true);

			assert!(Incremental::Bypass_Active());
		}

		assert!(!Incremental::Bypass_Active());
	})
	.join();

	assert!(Seen.is_ok());

	drop(Outer);

	assert!(!Incremental::Bypass_Active());

	let None_Guard = Incremental::Bypass_Scope::Inherit(false);

	assert!(None_Guard.is_none());

	assert!(!Incremental::Bypass_Active());

	let Outer_Again = Incremental::Bypass_Scope::Enter();

	assert!(Incremental::Bypass_Active());

	let Nested = Incremental::Bypass_Scope::Inherit(true);

	assert!(Incremental::Bypass_Active());

	drop(Nested);

	assert!(Incremental::Bypass_Active());

	let None_Active = Incremental::Bypass_Scope::Inherit(false);

	assert!(None_Active.is_none());

	assert!(Incremental::Bypass_Active());

	drop(Outer_Again);

	assert!(!Incremental::Bypass_Active());
}

use LibraryMaintain::Validate::Incremental;

use TestSupport::Serial;
