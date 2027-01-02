//! # Test::Validate::Extractor::Runtime::runtime_rust_hits_extract_use_trees_calls_and_nested_paths: Runtime Rust hits extract use trees calls and nested paths.

/// Runtime Rust hits extract use trees calls and nested paths.
#[test]
fn runtime_rust_hits_extract_use_trees_calls_and_nested_paths() {
	let Hits = Parse::Rust::Runtime::Extract_Runtime_Rust_Hits::Fn(
		r#"use Rest::Transpile::Helper;
use Syntactic::Parse;

fn Sample() {
	Script::Bind("x");
	let _ = Rest::Transpile("y");
	let _ = Syntactic::Parse::Fn("z");
	let _ = Outer(Script::Bind("nested"));
	let _: Option<Syntactic::Parse::Node> = None;
}
"#,
	)
	.expect("syn parses runtime rust source");

	let Observed: Vec<(String, usize)> =
		Hits.into_iter().map(|Each| (Each.ID, Each.Line)).collect();

	assert_eq!(
		Observed,
		vec![
			(String::from("Rest::Transpile call"), 1),
			(String::from("Syntactic/Style/Eliminate/oxc/tsrs call"), 2),
			(String::from("Script::Bind call"), 6),
			(String::from("Rest::Transpile call"), 7),
			(String::from("Syntactic/Style/Eliminate/oxc/tsrs call"), 8),
			(String::from("Script::Bind call"), 9),
			(String::from("Syntactic/Style/Eliminate/oxc/tsrs call"), 10),
		]
	);
}

use ::ValidateModel::Parse;
