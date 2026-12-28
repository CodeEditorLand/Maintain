//! # Test::Identity::Capture::Values::TheEmbeddedRecordIsTheSameIdentity: Assert the embedded version record round-trips and matches its build key

/// Assert the embedded version record round-trips and matches its build key
/// and version projection.
#[test]
fn Fn() {

	let Envelope:serde_json::Value =
		serde_json::from_str(LibraryMaintain::CLI::Version::Record::Const)
			.expect("the embedded record parses");

	let Build = Envelope["Build"]
		.as_str()
		.expect("the envelope states a build key")
		.to_string();

	assert_eq!(Build.len(), 64);

	let Record:Struct = serde_json::from_value(Envelope["Identity"].clone())
		.expect("the record round-trips");

	assert_eq!(Identity::Fingerprint::Fn(&Record).Text(), Build);

	assert_eq!(
		LibraryMaintain::CLI::Version::Identity::Const,

		format!("{}+Build.{}", Record.Version, &Build[..12])
	);
}

use std::cell::RefCell;

use Identity::{
	Capture,
	Configuration,
	Coverage,
	Dependency,
	Digest,
	Error,
	Fingerprint,
	Inventory,
	Profile,
	Schema,
	Snapshot,
	Struct,
};
