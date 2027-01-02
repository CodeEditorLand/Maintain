//! # Test::Validate::Extractor::Runtime::runtime_rust_hits_ignore_value_bindings_named_like_parser_crates: Runtime Rust hits ignore value bindings named like parser crates.

/// Runtime Rust hits ignore value bindings named like parser crates.
#[test]
fn runtime_rust_hits_ignore_value_bindings_named_like_parser_crates() {
	let Hits = Parse::Rust::Runtime::Extract_Runtime_Rust_Hits::Fn(
		r#"use Theme::StyleOf;

struct LocalStyle { Foreground: u32 }

fn Sample(Scope: u8, Style: LocalStyle) {
	let Style = StyleOf(Scope);
	let _ = Style.Foreground;
	let _ = Style.FontStyle;
	let Syntactic = LocalStyle { Foreground: 0 };
	let _ = Syntactic.Foreground;
	let _ = Syntactic::Parse::Fn("real parser call");
}
"#,
	)
	.expect("syn parses runtime rust source");

	let Observed: Vec<(String, usize)> =
		Hits.into_iter().map(|Each| (Each.ID, Each.Line)).collect();

	assert_eq!(
		Observed,
		vec![(String::from("Syntactic/Style/Eliminate/oxc/tsrs call"), 11)]
	);
}

use ::ValidateModel::Parse;
