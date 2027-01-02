//! # Test::VerifyCacheGc::Bypass::Bypass_Scope_Inherit_Carries_Bypass_Into_Pool_Workers: Bypass_Scope::Inherit carries the outer bypass into ordered pool workers.

/// Bypass_Scope::Inherit carries the outer bypass into ordered pool workers.
#[test]
fn Bypass_Scope_Inherit_Carries_Bypass_Into_Pool_Workers() {
	let _Serial = Serial::Fn();

	let Outer = Incremental::Bypass_Active();

	assert!(!Outer);

	let Normal = ::Runtime::Pool::Ordered::Fn::Fn(&[1usize, 2], |_| {
		let _Guard = Incremental::Bypass_Scope::Inherit(Outer);

		Incremental::Bypass_Active()
	})
	.expect("normal ordered pool");

	assert_eq!(Normal, vec![false, false]);

	let _Outer = Incremental::Bypass_Scope::Enter();

	let Outer = Incremental::Bypass_Active();

	assert!(Outer);

	let Workers = ::Runtime::Pool::Ordered::Fn::Fn(&[1usize, 2, 3], |_| {
		let _Guard = Incremental::Bypass_Scope::Inherit(Outer);

		Incremental::Bypass_Active()
	})
	.expect("bypass ordered pool");

	assert_eq!(Workers, vec![true, true, true]);
}

use LibraryMaintain::Validate::Incremental;
use TestSupport::Serial;
