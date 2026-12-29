//! # Test::Knowledge::Channel::Coverage::SkyChannels_Coverage: The generated SkyChannels rows cover every SkyEvent wire, name existing

/// The generated SkyChannels rows cover every SkyEvent wire, name existing
/// emitter files, and agree with a fresh Sky listener scan.
#[test]
fn Fn() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Land = Root.join("../..");

	let Common =
		Root.join("../Common/Configuration/Source/Workbench/IPC/SkyEvent.rs");

	let Source = std::fs::read_to_string(&Common)
		.expect("the Sky event source is readable");

	let Events = Extract::Fn::Fn(&Source, "SkyEvent.rs", "DefineSkyEvents")
		.expect("the Sky event table is extracted");

	assert_eq!(Events.len(), 192, "the Sky event table pin changed");

	let Mirror =
		Land.join("Element/Sky/Source/Function/Generated/SkyChannels.ts");

	let Text =
		std::fs::read_to_string(&Mirror).expect("SkyChannels.ts is readable");

	let Rows = crate::Support::SkyChannelRows::Fn(&Text);

	assert_eq!(Rows.len(), 194, "the SkyChannels row pin changed");

	assert!(
		Text.contains("export const SkyChannelCount = 194;"),
		"the SkyChannels count pin changed"
	);

	let Names:BTreeSet<&str> =
		Rows.iter().map(|Each| Each.Name.as_str()).collect();

	let Empty:Vec<&str> = Rows
		.iter()
		.filter(|Each| Each.EmittedFrom.is_empty())
		.map(|Each| Each.Name.as_str())
		.collect();

	assert!(
		Empty.is_empty(),
		"{} SkyChannels rows have no emitter: {Empty:?}",
		Empty.len()
	);

	let Missing:Vec<&str> = Events
		.iter()
		.map(|Each| Each.Wire.as_str())
		.filter(|Wire| {
			!Names.contains(Wire)
				&& !crate::Config::NoLiveEmitter::Const.contains(Wire)
		})
		.collect();

	assert!(
		Missing.is_empty(),
		"{} SkyEvent wires are absent from SkyChannels.ts and not allowlisted: \
		 {Missing:?}",
		Missing.len()
	);

	let mut MissingPaths:Vec<(String, String)> = Vec::new();

	for Row in &Rows {
		for Path in &Row.EmittedFrom {
			if !Land.join(Path).is_file() {
				MissingPaths.push((Row.Name.clone(), Path.clone()));
			}
		}
	}

	assert!(
		MissingPaths.is_empty(),
		"{} EmittedFrom paths do not exist: {MissingPaths:?}",
		MissingPaths.len()
	);

	let Spelled = SkyEventMirror::Spelled::Fn(&Land)
		.expect("the spelled event table resolves");

	let Paths = Walk::Fn::Fn(&Land.join("Element/Sky/Source"));

	let mut Listened:BTreeSet<String> = BTreeSet::new();

	for At in Paths {
		match At.extension().and_then(|Each| Each.to_str()) {
			Some("ts") | Some("tsx") => {},

			_ => continue,
		}

		let Text =
			std::fs::read_to_string(&At).expect("the Sky source is readable");

		let Relative = Relative::Fn(&Land, &At);

		for Each in SkyChannelExtract::Listen::TypeScript::Fn(
			&Text, &Relative, &Spelled,
		)
		.expect("the Sky listener scan parses")
		{
			Listened.insert(Each.Name);
		}
	}

	let mut Mismatched:Vec<(String, bool, bool)> = Vec::new();

	for Row in &Rows {
		let Scanned = Listened.contains(&Row.Name);

		if Row.ListenedFromSky != Scanned {
			Mismatched.push((Row.Name.clone(), Row.ListenedFromSky, Scanned));
		}
	}

	assert!(
		Mismatched.is_empty(),
		"{} ListenedFromSky rows disagree with the Sky listener scan: \
		 {Mismatched:?}",
		Mismatched.len()
	);

	let ListenerOnly:Vec<&String> =
		Listened.iter().filter(|Wire| !Names.contains(Wire.as_str())).collect();

	assert!(
		ListenerOnly.is_empty(),
		"{} scanned Sky listener wires have no SkyChannels row: {ListenerOnly:?}",
		ListenerOnly.len()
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
