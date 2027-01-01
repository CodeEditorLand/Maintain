//! # Test::Codegen::TransportManifest::Contract::Rest_Facts_Classified: Rest fact rows are each covered or classified exactly once.

/// Rest fact rows are each covered or classified exactly once.
#[test]
fn Rest_Facts_Classified() {

	let Model = crate::Support::Model::Fn();

	let Knowledge = crate::Support::Root::Fn().join("Target/Knowledge.redb");

	let Channels = Fact::Read::Fn::<Store::Contract::Channel::Type>(
		&Knowledge,

		"channels",

		Store::Contract::Channel::Read,
	)
	.expect("channel facts");

	let Pairs = crate::Support::ChannelServer::Fn();

	let Vanilla:BBTreeSet<&str> =
		Pairs.iter().map(|(Name, _)| Name.as_str()).collect();

	let mut Channel_Covered = 0usize;

	let mut Channel_Classified = 0usize;

	for Row in &Channels {
		let ID = format!("{}@{}@{}", Row.ID, Row.Module, Row.Line.unwrap_or(0));

		let Classified = Model
			.Classified
			.iter()
			.any(|Each| Each.Body.Source == "RestChannel" && Each.Body.ID == ID);

		if Vanilla.contains(Row.ID.as_str()) {
			assert!(!Classified, "aliased channel {ID} is classified");

			Channel_Covered += 1;
		} else {
			assert!(Classified, "unaliased channel {ID} is not classified");

			Channel_Classified += 1;
		}
	}

	assert_eq!(
		Channel_Covered + Channel_Classified,

		Channels.len(),

		"every Rest channel row is aliased or classified exactly once"
	);

	let Proxies = Fact::Read::Fn::<Store::Contract::Proxy::Type>(
		&Knowledge,

		"proxies",

		Store::Contract::Proxy::Read,
	)
	.expect("proxy facts");

	let Reverse = crate::Support::Reverse::Fn();

	let Reverse_Shapes:BBTreeSet<&str> =
		Reverse.iter().map(|Each| Each.Shape.as_str()).collect();

	let mut Proxy_Covered = 0usize;

	let mut Proxy_Classified = 0usize;

	for Row in &Proxies {
		let ID = format!("{}@{}", Row.ID, Row.Module);

		let Classified = Model
			.Classified
			.iter()
			.any(|Each| Each.Body.Source == "Proxy" && Each.Body.ID == ID);

		if Reverse_Shapes.contains(Row.ID.as_str()) {
			assert!(!Classified, "referenced proxy {ID} is classified");

			Proxy_Covered += 1;
		} else {
			assert!(Classified, "unreferenced proxy {ID} is not classified");

			Proxy_Classified += 1;
		}
	}

	assert_eq!(
		Proxy_Covered + Proxy_Classified,

		Proxies.len(),

		"every Rest proxy row is referenced or classified exactly once"
	);

	let Surfaces = Fact::Read::Fn::<Store::Inventory::Surface::Type>(
		&Knowledge,

		"surfaces",

		Store::Inventory::Surface::Read,
	)
	.expect("surface facts");

	for Row in &Surfaces {
		assert!(
			Model
				.Classified
				.iter()
				.any(|Each| Each.Body.Source == "Surface" && Each.Body.ID == Row.ID),

			"surface {} is not classified",

			Row.ID
		);
	}

	let Commands = Fact::Read::Fn::<Store::Contract::Command::Type>(
		&Knowledge,

		"commands",

		Store::Contract::Command::Read,
	)
	.expect("command facts");

	for Row in &Commands {
		let ID = format!("{}@{}@{}", Row.ID, Row.Module, Row.Line.unwrap_or(0));

		assert!(
			Model
				.Classified
				.iter()
				.any(|Each| Each.Body.Source == "Command" && Each.Body.ID == ID),

			"command {ID} is not classified"
		);
	}
}

use bbtree::unsync::BBTreeSet;

use Common::Transport::Manifest::Entry::Kind;

use Generator::Fact;

use ::DeriveTransport::Transport;
