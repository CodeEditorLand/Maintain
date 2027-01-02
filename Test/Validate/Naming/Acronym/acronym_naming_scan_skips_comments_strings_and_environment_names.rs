//! # Test::Validate::Naming::Acronym::acronym_naming_scan_skips_comments_strings_and_environment_names: Acronym naming scan skips comments strings and environment names.

/// Acronym naming scan skips comments strings and environment names.
#[test]
fn acronym_naming_scan_skips_comments_strings_and_environment_names() {

	use Check::Acronym_Naming::{Counts, Scan_Text};

	let mut Counts = Counts::default();

	Scan_Text(
		"Element/Example/Source/Library.rs",

		r##"
// BadJson in a line comment
/* BadGrpc in a block comment */
const Text:&str = "BadOtel";
const Raw:&str = r#"BadHttp in raw string"#;
const OTEL_EXPORTER_OTLP_ENDPOINT:&str = "x";
const GITHUB_TOKEN:&str = "y";
const __LAND_GRPC_ENDPOINT__:&str = "x";
const Wire:&str = "lifecycle:config:initialize mountain:exthost:request";
fn GoodUserID() { let _ = "BadWebsocket"; }
fn ParseJson() { let _ = 1; }
fn Identity() {}
"##,
		&mut Counts,
	);

	let Words:Vec<&str> = Counts.Words.keys().map(String::as_str).collect();

	assert!(Words.contains(&"ParseJson"), "{Words:?}");

	for Skipped in [
		"BadJson",

		"BadGrpc",

		"BadOtel",

		"BadHttp",

		"BadWebsocket",

		"OTEL_EXPORTER_OTLP_ENDPOINT",

		"GITHUB_TOKEN",

		"GoodUserID",

		"Identity",

		"__LAND_GRPC_ENDPOINT__",

		"lifecycle:config:initialize",

		"mountain:exthost:request",
	] {
		assert!(!Words.contains(&Skipped), "{Skipped} leaked into {Words:?}");
	}

	for Preserved in [
		"__LAND_GRPC_ENDPOINT__",

		"lifecycle:config:initialize",

		"mountain:exthost:request",
	] {
		assert!(!Counts.Abbreviations.contains_key(Preserved), "{Preserved}");

		assert!(!Counts.Action_Names.contains_key(Preserved), "{Preserved}");
	}

	let mut Script = Counts::default();

	Scan_Text(
		"Element/Example/Source/App.ts",

		"// BadJson\nconst Greeting = 'BadGrpc';\nconst Clean = \"BadOtel\";\nconst Global = window.__LAND_GRPC_ENDPOINT__;\nconst Wire = \"lifecycle:config:initialize mountain:exthost:request\";\nfunction ParseJson() {}\n",

		&mut Script,
	);

	assert!(Script.Words.contains_key("ParseJson"));

	assert!(!Script.Words.contains_key("BadJson"));

	assert!(!Script.Words.contains_key("BadGrpc"));

	assert!(!Script.Words.contains_key("BadOtel"));

	for Preserved in [
		"__LAND_GRPC_ENDPOINT__",

		"lifecycle:config:initialize",

		"mountain:exthost:request",
	] {
		assert!(!Script.Words.contains_key(Preserved), "{Preserved}");

		assert!(!Script.Abbreviations.contains_key(Preserved), "{Preserved}");

		assert!(!Script.Action_Names.contains_key(Preserved), "{Preserved}");
	}
}

use LibraryMaintain::Validate::Check;
