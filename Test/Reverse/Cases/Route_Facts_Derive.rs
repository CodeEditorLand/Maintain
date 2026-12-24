//! # Test::Reverse::Cases::Route_Facts_Derive: Route_Facts_Derive

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use LibraryMaintain::{Codegen::Generator::Reverse as ReverseCodegen, Derive::Reverse};

#[test]
fn Fn() {
	let Rows = Reverse::Fn::Fn(&crate::Support::Root::Fn()).expect("reverse rows derive");

	crate::Support::Check::Fn(&Rows);
}
