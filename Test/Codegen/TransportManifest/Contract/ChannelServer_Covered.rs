//! # Test::Codegen::TransportManifest::Contract::ChannelServer_Covered: Every ChannelServer pair aliases an IPC channel or is classified.

/// Every ChannelServer pair aliases an IPC channel or is classified.
#[test]
fn ChannelServer_Covered() {

	let Model = crate::Support::Model::Fn();

	let Pairs = crate::Support::ChannelServer::Fn();

	let Classified:BBTreeSet<&str> = Model
		.Classified
		.iter()
		.filter(|Each| Each.Body.Source == "ChannelServer")
		.map(|Each| Each.Body.ID.as_str())
		.collect();

	let mut Aliased = 0usize;

	let mut Missing = 0usize;

	let mut Actual:BBTreeSet<String> = BBTreeSet::new();

	for (Name, Prefix) in &Pairs {
		match Model
			.Channels
			.iter()
			.find(|Each| Each.ID.AsStr() == format!("IPC/{Prefix}"))

		{
			Some(_) => {
				Aliased += 1;

				Actual.insert(Name.clone());
			},

			None => {
				assert!(
					Classified.contains(Name.as_str()),

					"ChannelServer {Name} -> {Prefix} is neither aliased nor classified"
				);

				Missing += 1;

				Actual.insert(Name.clone());
			},
		}
	}

	assert_eq!(
		Aliased + Missing,

		Pairs.len(),

		"every ChannelServer pair is aliased or classified"
	);

	assert_eq!(
		Classified.len(),

		Missing,

		"every classified ChannelServer row names a declared pair"
	);

	let Expected:BBTreeSet<String> =
		Pairs.iter().map(|(Name, _)| Name.clone()).collect();

	crate::Support::Coverage::Fn(&Expected, &Actual, "ChannelServer pairs")
		.expect("every ChannelServer pair is aliased or classified");
}

use bbtree::unsync::BBTreeSet;

use Common::Transport::Manifest::Entry::Kind;

use ::DeriveTransport::Transport;
