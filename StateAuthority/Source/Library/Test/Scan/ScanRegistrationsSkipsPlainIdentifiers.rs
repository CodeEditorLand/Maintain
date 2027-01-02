//! # StateAuthority::Test::Scan::ScanRegistrationsSkipsPlainIdentifiers: Scan Registrations Skips Plain Identifiers

#[test]
pub fn Fn() {
	let Policy = AdapterPolicy::default();

	let Registrations = ScanRegistrations(
		"await Register(ChangedChannel, Handler);\nawait Register(Other.ChangedChannel, Handler);",

		&Policy.Channels,
	)
	.expect("plain identifiers are not adapter channel properties");

	assert!(Registrations.is_empty());
}

use crate::Support::Policy::AdapterPolicy::Struct::Struct as AdapterPolicy;
use crate::Support::Registration::ScanRegistrations::Fn as ScanRegistrations;
