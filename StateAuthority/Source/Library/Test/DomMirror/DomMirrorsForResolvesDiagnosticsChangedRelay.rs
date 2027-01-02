//! # StateAuthority::Test::DomMirror::DomMirrorsForResolvesDiagnosticsChangedRelay: Dom Mirrors For Resolves Diagnostics Changed Relay

#[test]
pub fn Fn() {
	let EventByChannel = ParseEventNames(
		"export default ({\n\tDiagnosticsChanged: \"sky://diagnostics/changed\",\n});",
	);

	let Mirrors = DeriveDomMirrorTable(
		"const DOMMirrorChannels: Readonly<Record<string, string>> = {\n\t[SkyEvent.DiagnosticsChanged]: \"cel:diagnostics:changed\",\n};",
	);

	let DomMirrors = DomMirrorsFor(
		&[String::from("SkyEvent.DiagnosticsChanged")],
		&EventByChannel,
		&Mirrors,
	);

	assert_eq!(
		DomMirrors,
		vec![DomMirror {
			Channel: String::from("SkyEvent.DiagnosticsChanged"),

			DomEvent: Some(String::from("cel:diagnostics:changed")),
		}]
	);
}

use crate::Model::Entry::DomMirror::Struct::Struct as DomMirror;
use crate::Support::Event::DeriveDomMirrorTable::Fn as DeriveDomMirrorTable;
use crate::Support::Event::DomMirrorsFor::Fn as DomMirrorsFor;
use crate::Support::Event::ParseEventNames::Fn as ParseEventNames;
