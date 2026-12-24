//! # Test::Reverse::Cases::Policy_Section_Matches_Derived_Rows: Policy_Section_Matches_Derived_Rows

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use LibraryMaintain::{Codegen::Generator::Reverse as ReverseCodegen, Derive::Reverse};

#[test]
fn Fn() {
	let Rows = Reverse::Fn::Fn(&crate::Support::Root::Fn()).expect("reverse rows derive");

	let Current = crate::Support::Read::Fn(&crate::Support::Root::Fn().join(crate::Config::PolicyPath::Const));

	let Rendered = ReverseCodegen::RenderPolicy::Fn(&Rows, &Current)
		.expect("the RouteFacts section renders");

	assert_eq!(
		Rendered, Current,
		"the committed RouteFacts section is not the derived projection"
	);
}
