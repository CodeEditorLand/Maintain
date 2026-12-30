//! # Test::Knowledge::Sync::Sky::Sky_Expression_Macro_Emits: The Rust emit reader descends into expression macro arguments.

/// The Rust emit reader reads `EmitMeasured` calls nested in expression macro
/// arguments with the enclosing local bindings, and records only emitter
/// callees, never comments, strings or other calls.
#[test]
fn Fn() {
	let Emits = SkyChannel::Extract::Emit::Rust::Fn(
		concat!(
			"fn failed_emit_records_gap() {\n",

			"	let Channel = \"sky://fixture/assert-failure\";\n",

			"	// EmitMeasured(\"sky://fixture/comment\") is only prose.\n",

			"	let _ = \"EmitMeasured(\\\"sky://fixture/string\\\")\";\n",

			"	assert_eq!(\n",

			"		EmitMeasured(Channel, json!({ \"a\": 1 }), |_, _| Err(\"gone\")),\n",

			"		Err(\"gone\")\n",

			"	);\n",

			"	assert!(EmitMeasured(\"sky://fixture/assert-direct\", json!({}), |_, _| Ok(())).is_ok());\n",

			"	NotAnEmitter(\"sky://fixture/non-emit\");\n",

			"}\n",
		),

		"Fixture.rs",

		&[],
	)
	.expect("the expression-macro fixture parses");

	let Names:Vec<&str> = Emits.iter().map(|Each| Each.Name.as_str()).collect();

	assert_eq!(
		Names,
		vec!["sky://fixture/assert-failure", "sky://fixture/assert-direct"]
	);
}

use std::path::PathBuf;

use ::DeriveChannel::{Channel::{Extract, Extract::RouteTable}, Stub};
use ::DeriveHandler::{Handler};
use ::DeriveSkyChannel::{SkyChannel};
use ::Derive::{Define};
