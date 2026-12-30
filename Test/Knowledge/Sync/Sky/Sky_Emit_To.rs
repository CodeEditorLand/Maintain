//! # Test::Knowledge::Sync::Sky::Sky_Emit_To: The Rust emit reader resolves `emit_to`'s channel, not its target.

/// The Rust emit reader resolves `emit_to`'s channel, not its target.
#[test]
fn Fn() {
	let Emits = SkyChannel::Extract::Emit::Rust::Fn(
		concat!(
			"fn f() {\n",

			"	let _ = handle.emit_to(\"main\", \"sky://fixture/emit-to\", payload);\n",

			"	let _ = Emitter::emit_to(&handle, \"main\", \"sky://fixture/ufcs\", payload);\n",

			"}\n",
		),

		"Fixture.rs",

		&[],
	)
	.expect("the fixture parses");

	let Names:Vec<&str> = Emits.iter().map(|Each| Each.Name.as_str()).collect();

	assert_eq!(Names, vec!["sky://fixture/emit-to", "sky://fixture/ufcs"]);
}

use std::path::PathBuf;

use ::DeriveChannel::{Channel::{Extract, Extract::RouteTable}, Stub};
use ::DeriveHandler::{Handler};
use ::DeriveSkyChannel::{SkyChannel};
use ::Derive::{Define};
