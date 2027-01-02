//! # StateAuthority::Test::DomMirror::DomMirrorsForResolvesDiagnosticsChangedRelay: Dom Mirrors For Resolves Diagnostics Changed Relay

#[test]
pub fn Fn() {
	let EventByChannel = ParseEventNames(
		"export default ({\n\tDiagnosticsChanged: \"sky://diagnostics/changed\",\n});",
	);

	let Mirrors = DeriveDomMirrorTable();

	assert_eq!(
		Mirrors,
		vec![
			(
				String::from("DiagnosticsChanged"),
				String::from("cel:diagnostics:changed")
			),
			(
				String::from("EditorApplyEdits"),
				String::from("cel:editor:applyEdits")
			),
			(
				String::from("EditorOpenDocument"),
				String::from("cel:editor:openDocument")
			),
			(
				String::from("EditorSaveAll"),
				String::from("cel:editor:saveAll")
			),
			(
				String::from("OutputReplace"),
				String::from("cel:output:replace")
			),
			(
				String::from("StatusBarDispose"),
				String::from("cel:statusbar:dispose")
			),
			(
				String::from("StatusBarDisposeEntry"),
				String::from("cel:statusbar:dispose-entry")
			),
			(
				String::from("StatusBarSetEntry"),
				String::from("cel:statusbar:set-entry")
			),
		]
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
