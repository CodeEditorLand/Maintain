//! # StateAuthority::Test::Gate::AdapterGateFactOfDerivesTerminalOwnershipExpressionFromSource: Adapter Gate Fact Of Derives Terminal Ownership Expression From Source

#[test]
pub fn Fn() {
	let Policy = ParseAdapterPolicy(
		r#"{"Families":{"Diagnostics":{"Channels":[]},"Terminal":{"Shape":"MainThreadTerminalServiceShape"}}}"#,
	)
	.expect("policy parses");

	let Source =
		"if (SkyTerminalAdapter.NativeExtensionHostOwns()) return;\n";

	let Gate = AdapterGateFactOf(Source, &Policy.Families);

	assert_eq!(
		Gate.Expression.as_deref(),
		Some("SkyTerminalAdapter.NativeExtensionHostOwns()")
	);

	assert_eq!(Gate.Symbol, "SkyTerminalAdapter.NativeExtensionHostOwns");

	assert!(Gate.Present);

	assert!(Gate.NativeRPC);

	let Missing = AdapterGateFactOf("const Other = 1;\n", &Policy.Families);

	assert_eq!(Missing.Expression, None);

	assert!(!Missing.Present);

	assert!(!Missing.NativeRPC);
}

use crate::Support::Gate::AdapterGateFactOf::Fn as AdapterGateFactOf;
use crate::Support::Policy::ParseAdapterPolicy::Fn as ParseAdapterPolicy;
