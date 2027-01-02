//! # Test::Codegen::TransportManifest::Coverage::Reverse_Routes_Covered: every reverse route row is an entry and a method/event of the reverse channel

/// Every reverse route row is an entry and a method/event of the reverse
/// channel.
#[test]
fn Reverse_Routes_Covered() {
	let Model = crate::Support::Model::Fn();

	let Rows = crate::Support::Reverse::Fn();

	let Notifications =
		Rows.iter().filter(|Each| Each.Kind == "Notification").count();

	let Requests = Rows.iter().filter(|Each| Each.Kind == "Request").count();

	assert_eq!(
		Notifications + Requests,
		Rows.len(),
		"every reverse route row is Request or Notification"
	);

	let Channel = Model
		.Channels
		.iter()
		.find(|Each| Each.NoticeID == "Reverse")
		.expect("Reverse channel");

	assert_eq!(Channel.Body.Kind, ChannelKind::Duplex, "reverse channel kind");

	assert_eq!(Channel.Body.Methods.len(), Requests, "reverse methods");

	assert_eq!(Channel.Body.Events.len(), Notifications, "reverse events");

	let Expected: BBTreeSet<String> = Rows
		.iter()
		.map(|Row| format!("Reverse/{}/{}", Row.Key, Row.Kind))
		.collect();

	let Actual: BBTreeSet<String> = Model
		.Entries
		.iter()
		.filter(|Each| Each.NoticeID.starts_with("Reverse/"))
		.map(|Each| Each.NoticeID.clone())
		.collect();

	crate::Support::Coverage::Fn(
		&Expected,
		&Actual,
		"reverse manifest entries",
	)
	.expect("every reverse route row has exactly one manifest entry");

	for Row in &Rows {
		let ID = format!("Reverse/{}/{}", Row.Key, Row.Kind);

		let Entry = Model
			.Entries
			.iter()
			.find(|Each| Each.NoticeID == ID)
			.unwrap_or_else(|| panic!("no reverse entry for {ID}"));

		match Row.Kind.as_str() {
			"Request" => {
				assert_eq!(Entry.Body.Kind, Kind::ChannelCall, "{ID} kind");

				assert!(
					Channel.Body.Methods.contains(&Row.Key),
					"{ID} not a reverse method"
				);
			},

			"Notification" => {
				assert_eq!(Entry.Body.Kind, Kind::ChannelEvent, "{ID} kind");

				assert!(
					Channel.Body.Events.contains(&Row.Key),
					"{ID} not a reverse event"
				);
			},

			Other => panic!("{ID} has unknown kind {Other}"),
		}

		assert!(Entry.Body.Proxy.is_some(), "{ID} proxy ref");

		assert_eq!(
			Entry.Body.Shape.Source,
			ShapeSource::Rest,
			"{ID} shape source"
		);

		assert!(!Entry.Body.Shape.Name.is_empty(), "{ID} shape name");

		assert_eq!(
			Entry.Body.ChannelID.as_ref().map(|Each| Each.AsStr()),
			Some("Reverse"),
			"{ID} channel id"
		);
	}
}

use bbtree::unsync::BBTreeSet;
use Common::Transport::Manifest::Entry::{ChannelKind, Kind, ShapeSource};
use ::DeriveTransport::Transport;
