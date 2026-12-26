//! # Test::Reverse::Cases::Route_Facts_Derive: Route_Facts_Derive

#[test]
fn Fn() {

	crate::Support::Check::Fn(
		&Reverse::Fn::Fn(&crate::Support::Root::Fn())
			.expect("reverse rows derive"),
	);
}

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use LibraryMaintain::{
	Codegen::Generator::Reverse as ReverseCodegen,
	Derive::Reverse,
};
