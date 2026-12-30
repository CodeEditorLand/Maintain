//! # Test::Knowledge::ExtractorEnvironment::Provider::Provider_Pinned_Swallow_Policy: The provider rows derive from the channel swallow policy in `Route::Swallow`

/// The provider rows derive from the channel swallow policy in `Route::Swallow`
/// and map to one swallow rule per active row.
#[test]
fn Fn() {
	let Rows = DeriveChannel::Provider::Fn::Fn(&crate::Support::LandRoot::Fn())
		.expect("the provider rows derive from Route::Swallow");

	assert!(!Rows.is_empty(), "the swallow policy yields provider rows");

	assert!(
		Rows.iter().all(|Each| {
			Each.Plane == "RendererMain"
				&& Each.State == "Active"
				&& !Each.Channel.is_empty()
		}),
		"every derived provider is an active RendererMain channel row"
	);

	let mut IDs:Vec<&str> = Rows.iter().map(|Each| Each.ID.as_str()).collect();

	IDs.sort();

	IDs.dedup();

	assert_eq!(IDs.len(), Rows.len(), "every derived provider has one id");

	for Each in &Rows {
		assert!(
			Store::Inventory::Provider::Validate(
				std::path::Path::new(""),
				Each
			)
			.is_ok(),
			"derived provider `{}` validates",
			Each.ID
		);
	}

	let Rules = Store::Inventory::Provider::Swallow_Rules::Fn(&Rows);

	assert_eq!(Rules.len(), Rows.len(), "every active row yields one rule");

	let Find = |Pattern:&str| {
		Rules
			.iter()
			.find(|Each| Each.0 == Pattern)
			.map(|Each| (Each.1.clone(), Each.2.clone()))
	};

	assert_eq!(
		Find("statusbar:set"),
		Some((String::from("SWALLOW"), String::from("Wind")))
	);

	assert_eq!(
		Find("telemetry:*"),
		Some((String::from("DISCARD"), String::from("None")))
	);

	assert_eq!(
		Find("MountainIPCInvoke"),
		Some((String::from("SWALLOW"), String::from("Mountain")))
	);

	assert_eq!(
		Find("scm:"),
		Some((String::from("SWALLOW"), String::from("Cocoon")))
	);
}

use std::path::PathBuf;

use ::DeriveChannel::{Channel::Extract as ChannelExtract, Stub::Extract as StubExtract};
use ::DeriveHandler::{Handler::Extract as HandlerExtract};
use ::DeriveSkyChannel::{SkyChannel::Extract as SkyChannelExtract};
use ::Derive::{Command::Extract as CommandExtract, Define::Extract as DefineExtract, Diff::Extract as DiffExtract, Registration::Extract as RegistrationExtract};
use ::DeriveDiscard::{Discard::Extract as DiscardExtract};
use ::DeriveRuntime::{Runtime::{Extract as RuntimeExtract, Resolve}};
use ::DeriveTrack::{Track::{Extract as TrackExtract, Project::Predicate}};
