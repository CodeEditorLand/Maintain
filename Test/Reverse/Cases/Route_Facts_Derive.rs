//! # Test::Reverse::Cases::Route_Facts_Derive: Route_Facts_Derive

#[test]
fn Route_Facts_Derive() {

	crate::Support::Check::Fn(
		&Reverse::Fn::Fn(&crate::Support::Root::Fn())
			.expect("reverse rows derive"),
	);
}

use DeriveReverse::Reverse;
