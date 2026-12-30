//! # Test::Knowledge::Sync::Helper::Sky_Legacy_Event_And_Helper_Provenance: Legacy modules and helper callers: a `//! ## Legacy` module contributes no

/// Legacy modules and helper callers: a `//! ## Legacy` module contributes no
/// rows, a module-level `EVENT` wire contributes one, and a
/// `...::<Module>::Fn` reference attributes the helper's wire to the caller.
#[test]
fn Fn() {
	assert!(
		SkyChannel::Extract::Emit::Rust::Fn(
			concat!(
				"//! ## Legacy\n",
				"//! unreachable\n",
				"fn f() { handle.emit(\"sky://fixture/legacy\", payload); }\n",
			),
			"Legacy.rs",
			&[],
		)
		.expect("the legacy fixture parses")
		.is_empty(),
		"a legacy module contributes no emits"
	);

	let Event = SkyChannel::Extract::Emit::Rust::Fn(
		"pub const EVENT:&str = \"sky://fixture/event\";\n",
		"VSCodeAPI/tile.rs",
		&[],
	)
	.expect("the event fixture parses");

	assert_eq!(Event.len(), 1);

	assert_eq!(Event[0].Name, "sky://fixture/event");

	assert!(
		SkyChannel::Extract::Helper::Resolve::Fn(
			&SkyChannel::Extract::Emit::Rust::Fn(
				"pub fn Fn() { handle.emit(\"sky://fixture/helper\", payload); }\n",

				"Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol/GenericRequest/Providers/DecorationsChanged.rs",

				&[],
			)
			.expect("the emitter fixture parses"),

			&SkyChannel::Extract::Helper::Helpers::Fn(
				concat!(
					"fn f() {\n",

					"	effect!(run_time, { Providers::DecorationsChanged::Fn(); });\n",

					"}\n",
				),

				"Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol/GenericRequest/Dispatcher.rs",
			)
			.expect("the helper fixture parses")
		)
		.iter()
		.any(|Each| {
			Each.Name == "sky://fixture/helper"
				&& Each.File.ends_with("Dispatcher.rs")
		}),

		"the helper caller is attributed the helper's wire"
	);
}

use std::path::PathBuf;

use ::DeriveChannel::{Channel::{Extract, Extract::RouteTable}, Stub};
use ::DeriveHandler::{Handler};
use ::DeriveSkyChannel::{SkyChannel};
use ::Derive::{Define};
