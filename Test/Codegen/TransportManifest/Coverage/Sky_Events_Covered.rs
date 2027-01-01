//! # Test::Codegen::TransportManifest::Coverage::Sky_Events_Covered: Every Common Sky event wire is an Event entry.

/// Every Common Sky event wire is an Event entry.
#[test]
fn Sky_Events_Covered() {
	let Model = crate::Support::Model::Fn();

	let Events = IPCSkyEvent::Enum::All();

	let Measured = crate::Support::Measurement::Fn();

	assert_eq!(
		Events.len(),
		Measured.ByFamily.get("SkyEvent").copied().unwrap_or(0),
		"SurfaceDescriptor SkyEvent family count equals the Common Sky events"
	);

	for Variant in Events {
		let Wire = Variant.AsStr();

		let Entry = Model
			.Entries
			.iter()
			.find(|Each| Each.NoticeID == format!("SkyEvent/{Wire}"))
			.unwrap_or_else(|| panic!("no SkyEvent entry for {Wire}"));

		assert_eq!(Entry.Body.Kind, Kind::Event, "{Wire} kind");

		assert_eq!(
			Entry.Body.Handler.Function,
			Variant.Name(),
			"{Wire} variant"
		);
	}

	let Expected: BBTreeSet<String> = Events
		.iter()
		.map(|Variant| format!("SkyEvent/{}", Variant.AsStr()))
		.collect();

	let Actual: BBTreeSet<String> = Model
		.Entries
		.iter()
		.filter(|Each| Each.NoticeID.starts_with("SkyEvent/"))
		.map(|Each| Each.NoticeID.clone())
		.collect();

	crate::Support::Coverage::Fn(
		&Expected,
		&Actual,
		"SkyEvent manifest entries",
	)
	.expect("every Common Sky event wire has exactly one manifest entry");
}

use bbtree::unsync::BBTreeSet;
use Common::{IPC::SkyEvent, Transport::Manifest::Entry::Kind};
use LibraryMaintain::Codegen::Engine::All;
use ::DeriveTransport::Transport;
