//! # Test::Knowledge::Channel::Table::Table: Assert the event table yields the input-box wire name, call site and joined

/// Assert the event table yields the input-box wire name, call site and joined
/// route.
#[test]
fn Fn() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../Common/Configuration/Source/Workbench/IPC/SkyEvent.rs");

	let Text =
		std::fs::read_to_string(&Root).expect("the event table is readable");

	let Events = Extract::Fn::Fn(&Text, "SkyEvent.rs", "DefineSkyEvents")
		.expect("the table is extracted");

	assert!(
		Events.len() > 20,
		"the table carries the whole event set, not a fragment"
	);

	assert!(
		Events.iter().any(|Each| {
			Each.Variant == "InputBoxShow"
				&& Each.Wire == "sky://input-box/show"
		}),
		"the input-box channel is derived from its variant"
	);

	assert!(
		Events.iter().any(|Each| Each.Variant == "UIShowMessageRequest"),
		"the request variants are in the same table"
	);

	let Provider = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
		"../Mountain/Configuration/Source/Environment/Interface/UserInterfaceProvider.rs",
	);

	let Source =
		std::fs::read_to_string(&Provider).expect("the provider is readable");

	let Calls = Extract::Call::Fn(&Source, "UserInterfaceProvider.rs")
		.expect("the call sites are extracted");

	assert!(
		Calls.iter().any(|Each| {
			Each.Variant == "InputBoxShow" && Each.Function == "ShowInputBox"
		}),
		"the emitter names the variant, and the enclosing function is the \
		 owner"
	);

	assert!(
		Extract::Closure::Fn(&Events, &Calls).iter().any(|Each| {
			Each.Variant == "InputBoxShow"
				&& Each.Wire == "sky://input-box/show"
				&& Each.Function == "ShowInputBox"
		}),
		"the emitter, the variant and the wire name join into one route"
	);
}

use std::{collections::BTreeSet, path::PathBuf};
use LibraryMaintain::Codegen::Sync::Registry::Channel as ChannelMirror;
use LibraryMaintain::Codegen::Sync::Registry::SkyEvent as SkyEventMirror;
use LibraryMaintain::Codegen::Sync::Relative;
use LibraryMaintain::Codegen::Sync::Walk;
use Derive::Channel::Extract;
use Derive::Handler::Extract as HandlerExtract;
use Derive::SkyChannel::Extract as SkyChannelExtract;
