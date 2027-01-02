//! # StateAuthority::Test::Scan::ScanRegistrationsRefusesUnresolvedAdapterChannelProperty: Scan Registrations Refuses Unresolved Adapter Channel Property

#[test]
pub fn Fn() {
	let Policy = ParseAdapterPolicy(
		r#"{"Families":{"Diagnostics":{"Channels":[{"Key":"Changed","SkyEvent":"DiagnosticsChanged"}]}}}"#,
	)
	.expect("policy parses");

	let Error = ScanRegistrations(
		"await Register(SkyDiagnosticsAdapter.MissingChannel, Handler);",
		&Policy.Channels,
	)
	.expect_err("unresolved adapter channel must be refused");

	assert!(Error.contains("SkyDiagnosticsAdapter.MissingChannel"));
}

use crate::Support::Policy::ParseAdapterPolicy::Fn as ParseAdapterPolicy;
use crate::Support::Registration::ScanRegistrations::Fn as ScanRegistrations;
