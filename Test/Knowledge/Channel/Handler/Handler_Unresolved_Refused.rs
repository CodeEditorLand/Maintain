//! # Test::Knowledge::Channel::Handler::Handler_Unresolved_Refused: An ARRT module with neither a vocabulary/channel match nor an override row

/// An ARRT module with neither a vocabulary/channel match nor an override row
/// is refused; an override row resolves the module explicitly.
#[test]
fn Fn() {
	let Base = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers";

	let Empty = HandlerExtract::Record::WireTable::Fn("", "");

	assert!(
		HandlerExtract::Read::Join::Fn(
			"pub async fn Fn() {}\n",
			&format!("{Base}/NoSuchModule.rs"),
			&Empty,
		)
		.is_err(),
		"an ARRT module with neither a vocabulary/channel match nor an override \
		 row must fail generation"
	);

	let Pinned = HandlerExtract::Read::Join::Fn(
		"pub async fn Fn() {}\n",
		&format!("{Base}/Utilities/LocalhostURL/Get.rs"),
		&Empty,
	)
	.expect("an explicit override row resolves the module");

	assert_eq!(Pinned.len(), 1);

	assert_eq!(Pinned[0].WireName, "utilities:localhostURL:get");
}

use std::{collections::BTreeSet, path::PathBuf};
use LibraryMaintain::Codegen::Sync::Registry::Channel as ChannelMirror;
use LibraryMaintain::Codegen::Sync::Registry::SkyEvent as SkyEventMirror;
use LibraryMaintain::Codegen::Sync::Relative;
use LibraryMaintain::Codegen::Sync::Walk;
use Derive::Channel::Extract;
use Derive::Handler::Extract as HandlerExtract;
use Derive::SkyChannel::Extract as SkyChannelExtract;
