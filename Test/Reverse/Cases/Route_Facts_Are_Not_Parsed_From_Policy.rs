//! # Test::Reverse::Cases::Route_Facts_Are_Not_Parsed_From_Policy: Route_Facts_Are_Not_Parsed_From_Policy

#[test]
fn Fn() {

	// The policy parser must ignore the generated RouteFacts section: replace
	// it with an empty array and prove the authored policy still parses.
	let Current = crate::Support::Read::Fn(
		&crate::Support::Root::Fn().join(crate::Config::PolicyPath::Const),
	);

	let Start = Current
		.find("export const RouteFacts")
		.expect("the policy has a RouteFacts section");

	let End = Current[Start..]
		.find("\nexport const LegacyAliasGroups")
		.map(|Offset| Start + Offset)
		.expect("the policy has a LegacyAliasGroups marker");

	let Mutated = format!(
		"{}export const RouteFacts: ReadonlyArray<{{ readonly Key: string; readonly Kind: \"Notification\" | \"Request\"; readonly Shape: string; readonly Proxy: string }}> = [];\n{}",

		&Current[..Start],

		&Current[End..]
	);

	let Parsed = Reverse::Extract::Fn::Fn(&Mutated, "mutated ReversePolicy.ts")
		.expect("the policy parses without its RouteFacts rows");

	assert!(
		!Parsed.RouteKeys.is_empty(),

		"the RouteKeyGroups allowlist was not read"
	);

	assert!(
		!Parsed.RouteBindings.is_empty(),

		"the RouteBindings targets were not read"
	);

	assert!(
		!Parsed.RouteKinds.is_empty(),

		"the RouteKindOverrides kinds were not read"
	);

	// The derived rows are stable across two runs (deterministic scan).
	let Rows = Reverse::Fn::Fn(&crate::Support::Root::Fn())
		.expect("reverse rows derive");

	assert_eq!(
		Rows,

		Reverse::Fn::Fn(&crate::Support::Root::Fn())
			.expect("reverse rows derive again"),

		"derivation is not deterministic"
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
