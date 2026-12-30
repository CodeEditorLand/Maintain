//! # Test::Knowledge::Sync::Handler::Handler_Rows: A synthetic handler fixture yields one record with its wire name.

/// A synthetic handler fixture yields one record with its wire name.
#[test]
fn Fn() {
	let Found = Handler::Extract::Read::Fn::Fn(
		concat!(
			"pub async fn handle_file_read() {}\n",
			"async fn handle_private() {}\n",
			"pub fn handle_sync() {}\n",
			"pub async fn handle_storage_get_items() {}\n",
		),
		"Fixture.rs",
	)
	.expect("the fixture parses");

	assert_eq!(Found.len(), 2);

	assert_eq!(Found[0].FunctionName, "handle_file_read");

	assert_eq!(Found[0].WireName, "file:read");

	assert_eq!(Found[0].File, "Fixture.rs");

	assert_eq!(Found[1].WireName, "storage:getItems");
}

use std::path::PathBuf;

use ::DeriveChannel::{Channel::{Extract, Extract::RouteTable}, Stub};
use ::DeriveHandler::{Handler};
use ::DeriveSkyChannel::{SkyChannel};
use ::Derive::{Define};
