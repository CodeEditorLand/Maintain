//! # Test::Knowledge::Channel::Coverage::Sky_Live_Caller_Provenance: The previously legacy-only rows name live callers; the dead task channels

/// The previously legacy-only rows name live callers; the dead task channels
/// are absent from the catalog.
#[test]
fn Fn() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Land = Root.join("../..");

	let Mirror =
		Land.join("Element/Sky/Source/Function/Generated/SkyChannels.ts");

	let Text =
		std::fs::read_to_string(&Mirror).expect("SkyChannels.ts is readable");

	let Rows = crate::Support::SkyChannelRows::Fn(&Text);

	for (Wire, Caller) in {
		let Eliminated:[(&str, &str); 4] = [
			(
				"sky://decorations/changed",
				"RPC/CocoonService/GenericRequest/Dispatcher.rs",
			),
			("sky://editor/saveAll", "VSCodeAPI/workspace/saveAll.rs"),
			(
				"sky://output/hide",
				"RPC/CocoonService/GenericNotification/Dispatcher.rs",
			),
			(
				"sky://progress/update",
				"Track/Effect/CreateEffectForRequest/MainThread",
			),
		];

		Eliminated
	} {
		let Row = Rows
			.iter()
			.find(|Each| Each.Name.as_str() == Wire)
			.unwrap_or_else(|| panic!("missing catalog row {Wire}"));

		// The split MainThread domain can be the flat router file or a leaf
		// under the `MainThread/` tree.
		let Live = if Wire == "sky://progress/update" {
			Row.EmittedFrom.iter().any(|Path| Path.contains(Caller))
		} else {
			Row.EmittedFrom.iter().any(|Path| Path.ends_with(Caller))
		};

		assert!(
			Live,
			"{Wire} provenance omits live caller {Caller}: {:?}",
			Row.EmittedFrom
		);
	}

	for Wire in ["sky://webview/findInFrame", "sky://webview/stopFindInFrame"] {
		let Row = Rows
			.iter()
			.find(|Each| Each.Name.as_str() == Wire)
			.unwrap_or_else(|| panic!("missing catalog row {Wire}"));

		assert!(
			Row.EmittedFrom.iter().any(|Path| {
				Path.ends_with("IPC/WindServiceHandlers/Webview.rs")
			}),
			"{Wire} provenance omits the live Webview.rs emitter: {:?}",
			Row.EmittedFrom
		);

		for NonEmitter in [
			"SkyEmit/WebviewLifecycle.rs",
			"Track/Effect/CreateEffectForRequest/Webview.rs",
			"Server/Notification/WebviewLifecycle.rs",
			"GenericNotification/Dispatcher.rs",
			"MountainVinegRPCService.rs",
		] {
			// The split Webview domain can be the flat router file or any leaf
			// under the `Webview/` tree, so exclude the whole tree.
			let Named = if NonEmitter
				== "Track/Effect/CreateEffectForRequest/Webview.rs"
			{
				Row.EmittedFrom.iter().any(|Path| {
					Path.contains("Track/Effect/CreateEffectForRequest/Webview")
				})
			} else {
				Row.EmittedFrom.iter().any(|Path| Path.ends_with(NonEmitter))
			};

			assert!(
				!Named,
				"{Wire} provenance still names non-emitter {NonEmitter}: {:?}",
				Row.EmittedFrom
			);
		}
	}

	for Dead in [
		"sky://task/execute",
		"sky://task/terminate",
		"sky://terminal/closed",
		"sky://terminal/opened",
	] {
		assert!(
			!Rows.iter().any(|Each| Each.Name.as_str() == Dead),
			"dead channel {Dead} is still in the catalog"
		);
	}
}

use std::{collections::BTreeSet, path::PathBuf};
use LibraryMaintain::Codegen::Sync::Registry::Channel as ChannelMirror;
use LibraryMaintain::Codegen::Sync::Registry::SkyEvent as SkyEventMirror;
use LibraryMaintain::Codegen::Sync::Relative;
use LibraryMaintain::Codegen::Sync::Walk;
use Derive::Channel::Extract;
use Derive::Handler::Extract as HandlerExtract;
use Derive::SkyChannel::Extract as SkyChannelExtract;
