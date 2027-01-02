//! # StateAuthority::Test::Policy::ParseAdapterPolicyMapsSkyEventAndLiteralChannelRows: Parse Adapter Policy Maps Sky Event And Literal Channel Rows

#[test]
pub fn Fn() {
	let Policy = ParseAdapterPolicy(
		r#"{"Families":{"LanguageFeatures":{"Channels":[{"Key":"CancelRequest","Channel":"language:cancelRequest"}]},"Diagnostics":{"Channels":[{"Key":"Changed","Channel":"sky://diagnostics/changed","SkyEvent":"DiagnosticsChanged"}]}}}"#,
	)
	.expect("policy parses");

	assert_eq!(
		ResolveAdapterChannel(
			"SkyDiagnosticsAdapter.ChangedChannel",
			&Policy.Channels
		)
		.as_deref(),
		Some("SkyEvent.DiagnosticsChanged")
	);

	assert_eq!(
		ResolveAdapterChannel(
			"SkyLanguageFeaturesAdapter.CancelRequestChannel",
			&Policy.Channels
		)
		.as_deref(),
		Some("language:cancelRequest")
	);

	assert_eq!(
		ResolveAdapterChannel(
			"SkyDiagnosticsAdapter.Changed",
			&Policy.Channels
		),
		None
	);
}

use crate::Support::Policy::ParseAdapterPolicy::Fn as ParseAdapterPolicy;
use crate::Support::Policy::ResolveAdapterChannel::Fn as ResolveAdapterChannel;
