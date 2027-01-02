//! # Watch::Tests: unit tests for watch port, variant, environment and verb resolution
//!
//! Unit tests for `Watch`. Not executed while builds are paused; run with
//! `cargo test -p Maintain --lib watch` after Maintain is rebuilt.

use std::path::Path;

use super::{Environment, Port, Variant, Verb};

#[test]
fn PortPrefersTheFlagThenTheEnvironmentThen8129() {
	assert_eq!(Port::Fn(Some(9000), Some("8129")), 9000);

	assert_eq!(Port::Fn(None, Some(" 8130 ")), 8130);

	assert_eq!(Port::Fn(None, Some("0")), 0);

	assert_eq!(Port::Fn(None, None), 8129);

	assert_eq!(Port::Fn(None, Some("")), 8129);

	assert_eq!(Port::Fn(None, Some("not-a-port")), 8129);
}

#[test]
fn VariantPrefersTheFlagThenTheEnvironmentThenMountain() {
	assert_eq!(Variant::Fn(Some(String::from("Web")), Some("Mountain")), "Web");

	assert_eq!(Variant::Fn(None, Some(" Sky ")), "Sky");

	assert_eq!(Variant::Fn(None, None), "Mountain");

	assert_eq!(Variant::Fn(None, Some("  ")), "Mountain");

	assert_eq!(Variant::Fn(Some(String::from("  ")), Some("Sky")), "Sky");
}

#[test]
fn EnvironmentPublishesTauriDevAndPutsNodeModulesBinFirstOnPath() {
	let Root = Path::new("/Land");

	let Pairs = Environment::Fn(Root, 8129, "Mountain");

	let Get = |Key: &str| {
		Pairs
			.iter()
			.find(|(Name, _)| Name == Key)
			.map(|(_, Value)| Value.as_str())
	};

	assert_eq!(Get("LiveReloadPort"), Some("8129"));

	assert_eq!(Get("TauriDev"), Some("true"));

	assert_eq!(Get("Variant"), Some("Mountain"));

	assert_eq!(
		std::env::split_paths(Get("PATH").expect("PATH pair"))
			.next()
			.expect("first PATH entry"),
		Root.join("node_modules").join(".bin")
	);
}

#[test]
fn VerbIsTheLiveRestWatchWithTheResolvedPortAndVariant() {
	match Verb::Fn(8131, "Mountain").expect("Watch --Live parses") {
		Rest::CLI::Parser::Verb::ParserVerbEnum::Watch {
			Input,

			Output,

			Live,

			Port,

			Variant,

			Target,

			Module,
			..
		} => {
			assert!(Input.is_none() && Output.is_none());

			assert!(Live);

			assert_eq!(Port, Some(8131));

			assert_eq!(Variant.as_deref(), Some("Mountain"));

			assert_eq!(Target, "esnext");

			assert_eq!(Module, "esmodule");
		},

		_ => panic!("expected the Rest Watch verb"),
	}
}
