//! # Test::Reverse::Cases::Route_Facts_Derive: Route_Facts_Derive

#[test]
fn Fn() {
	crate::Support::Check::Fn(
		&Reverse::Fn::Fn(&crate::Support::Root::Fn())
			.expect("reverse rows derive"),
	);
}

use std::path::{Path, PathBuf};

use ::CodegenReverse::Reverse as ReverseCodegen;
use DeriveReverse::Reverse;
