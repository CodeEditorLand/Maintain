//! # StateAuthority::Test::Scan::ScanRegistrationsResolvesAdapterChannelPropertyThroughPolicy: Scan Registrations Resolves Adapter Channel Property Through Policy

#[test]
pub fn Fn() {
	let Policy = ParseAdapterPolicy(
		r#"{"Families":{"Diagnostics":{"Channels":[{"Key":"Changed","Channel":"sky://diagnostics/changed","SkyEvent":"DiagnosticsChanged","RoundTrip":false}]}}}"#,
	)
	.expect("policy parses");

	let Source = r#"await Register(SkyDiagnosticsAdapter.ChangedChannel, Handler);
await Register("sky://literal/channel", Handler);
await Register(SkyEvent.StatusBarUpdate, Handler);"#;

	let Registrations =
		ScanRegistrations(Source, &Policy.Channels).expect("registrations");

	let Tokens: Vec<&str> =
		Registrations.iter().map(|(Token, ..)| Token.as_str()).collect();

	assert_eq!(
		Tokens,
		vec![
			"SkyEvent.DiagnosticsChanged",
			"sky://literal/channel",
			"SkyEvent.StatusBarUpdate",
		]
	);
}

use crate::Support::Policy::ParseAdapterPolicy::Fn as ParseAdapterPolicy;
use crate::Support::Registration::ScanRegistrations::Fn as ScanRegistrations;
