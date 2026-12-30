//! # Test::Knowledge::Sync::Helper::Sky_Helper_And_Tuple_Emits: The Rust emit reader resolves an `Emit*` helper whose channel is argument 1

/// The Rust emit reader resolves an `Emit*` helper whose channel is argument 1
/// and a `LogSkyEmit` channel bound by destructuring a tuple-returning helper.
#[test]
fn Fn() {
	let Emits = SkyChannel::Extract::Emit::Rust::Fn(
		concat!(
			"fn EmitSky(handle:&Handle, Channel:&str, Payload:Value) {\n",
			"	let _ = handle.emit(Channel, Payload);\n",
			"}\n",
			"fn AlreadyOpenEvent(uri:&str) -> (&'static str, Value) {\n",
			"	(\"sky://fixture/focus\", payload(uri))\n",
			"}\n",
			"fn f() {\n",
			"	EmitSky(handle, \"sky://fixture/helper\", payload);\n",
			"	let (Channel, Payload) = AlreadyOpenEvent(\"x\");\n",
			"	LogSkyEmit(handle, Channel, Payload);\n",
			"}\n",
		),
		"Fixture.rs",
		&[],
	)
	.expect("the fixture parses");

	let Names:Vec<&str> = Emits.iter().map(|Each| Each.Name.as_str()).collect();

	assert_eq!(Names, vec!["sky://fixture/helper", "sky://fixture/focus"]);
}

use std::path::PathBuf;

use ::DeriveChannel::{Channel::{Extract, Extract::RouteTable}, Stub};
use ::DeriveHandler::{Handler};
use ::DeriveSkyChannel::{SkyChannel};
use ::Derive::{Define};
