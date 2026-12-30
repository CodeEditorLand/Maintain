//! # Test::Knowledge::Sync::Handler::Handler_ArrT_Exports: An ARRT handler export yields one row with its module path and derived wire.

/// An ARRT handler export yields one row with its module path and derived wire.
#[test]
fn Fn() {
	let Found = Handler::Extract::Read::Fn::Fn(
		concat!(
			"pub async fn Fn() {}\n",

			"pub fn Route() {}\n",

			"fn Fn() {}\n",

			"pub async fn helper() {}\n",
		),

		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Dispatch/Commands/Execute.rs",
	)
	.expect("the fixture parses");

	assert_eq!(Found.len(), 2);

	assert_eq!(Found[0].FunctionName, "Fn");

	assert_eq!(Found[0].WireName, "dispatch:commands:execute");

	assert_eq!(Found[0].Module, "Dispatch::Commands::Execute");

	assert_eq!(Found[1].FunctionName, "Route");

	assert!(
		Handler::Extract::Read::Fn::Fn("pub async fn Fn() {}\n", "Fixture.rs")
			.expect("the fixture parses")
			.is_empty(),
		"an ARRT export outside the tree is ignored"
	);

	assert!(
		{
			let Pinned = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Dispatch/Commands/Execute.rs";

			Handler::Extract::Read::Fn::Fn(
				&std::fs::read_to_string(
					PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
						"../Mountain/Configuration/Source/IPC/WindServiceHandlers/Dispatch/Commands/Execute.rs",
					),
				)
				.expect("the pinned handler is readable"),

				Pinned,
			)
			.expect("the pinned handler parses")
			.iter()
			.any(|Row| {
			Row.Module == "Dispatch::Commands::Execute"
				&& Row.FunctionName == "Fn"
				&& Row.WireName == "dispatch:commands:execute"
			})
		},
		"the pinned Commands::Execute export is extracted"
	);
}

use std::path::PathBuf;

use ::DeriveChannel::{Channel::{Extract, Extract::RouteTable}, Stub};
use ::DeriveHandler::{Handler};
use ::DeriveSkyChannel::{SkyChannel};
use ::Derive::{Define};
