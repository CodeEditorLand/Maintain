//! # StateAuthority::Test::Source::RealSkyBridgeSourcesResolveAdapterChannelAndTerminalGate: Real Sky Bridge Sources Resolve Adapter Channel And Terminal Gate

#[test]
pub fn Fn() {
	let Root =
		std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");

	let Policy = ParseAdapterPolicy(
		&Read(&Root, SkyBridgePolicyPath).expect("policy"),
	)
	.expect("policy parses");

	let Diagnostics =
		Read(&Root, &format!("{BridgeDirectory}/InstallDiagnostics.ts"))
			.expect("diagnostics installer");

	let Registrations = ScanRegistrations(&Diagnostics, &Policy.Channels)
		.expect("diagnostics registrations");

	let Channels = DeriveChannels(&Registrations);

	assert_eq!(Channels, vec![String::from("SkyEvent.DiagnosticsChanged")]);

	let Gate =
		GateFactOf(&Diagnostics, "NativeExtensionHostOwnsDiagnostics");

	assert_eq!(
		Gate.Expression.as_deref(),
		Some("SkyDiagnosticsAdapter.NativeExtensionHostOwns()")
	);

	assert!(Gate.Present);

	let Bridge = Read(&Root, SkyBridgePath).expect("sky bridge");

	let EventByChannel = ParseEventNames(
		&Read(&Root, SkyEventPath).expect("sky event table"),
	);

	let Mirrors = DeriveDomMirrorTable(&Bridge);

	let DomMirrors = DomMirrorsFor(&Channels, &EventByChannel, &Mirrors);

	assert!(DomMirrors.contains(&DomMirror {
		Channel: String::from("SkyEvent.DiagnosticsChanged"),

		DomEvent: Some(String::from("cel:diagnostics:changed")),
	}));

	let Terminal = Read(&Root, ProgressTerminalWorkSpacePath)
		.expect("terminal installer");

	let TerminalGate = AdapterGateFactOf(&Terminal, &Policy.Families);

	assert_eq!(
		TerminalGate.Expression.as_deref(),
		Some("SkyTerminalAdapter.NativeExtensionHostOwns()")
	);

	assert!(TerminalGate.Present);

	assert!(TerminalGate.NativeRPC);
}

use crate::Constant::Source::BridgeDirectory::Const as BridgeDirectory;
use crate::Constant::Source::ProgressTerminalWorkSpacePath::Const as ProgressTerminalWorkSpacePath;
use crate::Constant::Source::SkyBridgePath::Const as SkyBridgePath;
use crate::Constant::Source::SkyBridgePolicyPath::Const as SkyBridgePolicyPath;
use crate::Constant::Source::SkyEventPath::Const as SkyEventPath;
use crate::Model::Entry::DomMirror::Struct::Struct as DomMirror;
use crate::Support::Event::DeriveDomMirrorTable::Fn as DeriveDomMirrorTable;
use crate::Support::Event::DomMirrorsFor::Fn as DomMirrorsFor;
use crate::Support::Event::ParseEventNames::Fn as ParseEventNames;
use crate::Support::Gate::AdapterGateFactOf::Fn as AdapterGateFactOf;
use crate::Support::Gate::GateFactOf::Fn as GateFactOf;
use crate::Support::Policy::ParseAdapterPolicy::Fn as ParseAdapterPolicy;
use crate::Support::Registration::DeriveChannels::Fn as DeriveChannels;
use crate::Support::Registration::ScanRegistrations::Fn as ScanRegistrations;
use crate::Support::Source::Read::Fn as Read;
