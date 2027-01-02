//! # StateAuthority::Test::Gate::GateFactOfDerivesConstAndRefusesMissingSymbol: Gate Fact Of Derives Const And Refuses Missing Symbol

#[test]
pub fn Fn() {
	let Source = "const NativeExtensionHostOwnsDiagnostics =\n\t\tSkyDiagnosticsAdapter.NativeExtensionHostOwns();\n";

	let Gate = GateFactOf(Source, "NativeExtensionHostOwnsDiagnostics");

	assert_eq!(
		Gate.Expression.as_deref(),
		Some("SkyDiagnosticsAdapter.NativeExtensionHostOwns()")
	);

	assert!(Gate.Present);

	assert!(Gate.NativeRPC);

	let Missing = GateFactOf(Source, "NativeTerminalStockOwnsExtHost");

	assert_eq!(Missing.Expression, None);

	assert!(!Missing.Present);

	assert!(!Missing.NativeRPC);
}

use crate::Support::Gate::GateFactOf::Fn as GateFactOf;
