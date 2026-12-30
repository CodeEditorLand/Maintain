//! # Test::Knowledge::Channel::Coverage::SkyChannels_Coverage: The derived Sky channel rows cover every SkyEvent wire, name existing

/// The derived Sky channel rows cover every SkyEvent wire, name existing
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

	assert!(!Events.is_empty(), "the Sky event table is non-empty");

	let Rows = ::DeriveSkyChannel::SkyChannel::Rows::Fn(&Land)
		.expect("the Sky channel rows derive");

	assert!(!Rows.is_empty(), "the derived Sky channel rows are non-empty");

	let Names:BBTreeSet<&str> =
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
		"{} SkyEvent wires are absent from SkyChannels and not allowlisted: \
		 {Missing:?}",
		Missing.len()
	);

	let First = Events
		.first()
		.expect("the Sky event table has at least one wire")
		.Wire
		.as_str();

	let Negative:BBTreeSet<&str> = Names
		.iter()
		.copied()
		.filter(|Wire| *Wire != First)
		.collect();

	let Detected:Vec<&str> = Events
		.iter()
		.map(|Each| Each.Wire.as_str())
		.filter(|Wire| {
			!Negative.contains(Wire)
				&& !crate::Config::NoLiveEmitter::Const.contains(Wire)
		})
		.collect();

	assert_eq!(
		Detected.len(),
		1,
		"negative control: removing a SkyChannels row must be detected"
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

	let Spelled = ::DeriveChannel::SkyEvent::Spelled::Fn(&Land)
		.expect("the spelled event table resolves");

	let Paths = ::Runtime::Walk::Source::Fn(&Land.join("Element/Sky/Source"));

	let mut Listened:BBTreeSet<String> = BBTreeSet::new();

	for At in Paths {
		match At.extension().and_then(|Each| Each.to_str()) {
			Some("ts") | Some("tsx") => {},

			_ => continue,
		}

		let Text =
			std::fs::read_to_string(&At).expect("the Sky source is readable");

		let Relative = ::Spatial::Path::Relative_Or::Fn(&Land, &At);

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

use std::path::PathBuf;

use bbtree::unsync::BBTreeSet;
use ::CodegenSync::Sync::Registry::{
	Channel as ChannelMirror,
	SkyEvent as SkyEventMirror,
};
use ::DeriveChannel::{Channel::Extract};
use ::DeriveHandler::{Handler::Extract as HandlerExtract};
use ::DeriveSkyChannel::{SkyChannel::Extract as SkyChannelExtract};
