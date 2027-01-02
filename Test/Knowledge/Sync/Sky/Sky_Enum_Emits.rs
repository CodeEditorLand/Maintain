//! # Test::Knowledge::Sync::Sky::Sky_Enum_Emits: the Rust emit reader resolves `SkyEvent::Enum::<Variant>.AsStr()` through the event table, the `LogSkyEmit` channel argument and a local `let`

/// The Rust emit reader resolves `SkyEvent::Enum::<Variant>.AsStr()` through
/// the event table, the `LogSkyEmit` channel argument and a local `let`.
#[test]
fn Sky_Enum_Emits() {
	let Events = vec![
		DeriveChannel::Channel::Project::Event::ProjectEventRow {
			Variant: "DocumentsOpen".to_string(),

			Wire: "sky://documents/open".to_string(),
		},
		DeriveChannel::Channel::Project::Event::ProjectEventRow {
			Variant: "TreeViewCreate".to_string(),

			Wire: "sky://treeview/create".to_string(),
		},
	];

	let Emits = SkyChannel::Extract::Emit::Rust::Fn(
		concat!(
			"fn f() {\n",
			"	handle.emit(SkyEvent::Enum::DocumentsOpen.AsStr(), payload);\n",
			"	LogSkyEmit(&handle, SkyEvent::Enum::DocumentsOpen.AsStr(), payload);\n",
			"	let Event_Name = SkyEvent::Enum::TreeViewCreate.AsStr().to_string();\n",
			"	handle.emit(Event_Name, payload);\n",
			"}\n",
		),
		"Fixture.rs",
		&Events,
	)
	.expect("the fixture parses");

	let Names: Vec<&str> =
		Emits.iter().map(|Each| Each.Name.as_str()).collect();

	assert_eq!(
		Names,
		vec![
			"sky://documents/open",
			"sky://documents/open",
			"sky://treeview/create"
		]
	);

	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Raw = ::DeriveChannel::SkyEvent::Raw::Fn(
		Root.parent().and_then(|Each| Each.parent()).expect("land root"),
	)
	.expect("the event table reads");

	let Open = std::fs::read_to_string(Root.join(
		"../Mountain/Configuration/Source/Environment/Workspace/DocumentProvider/OpenDocument.rs",
	))
	.expect("OpenDocument.rs is readable");

	let Found =
		SkyChannel::Extract::Emit::Rust::Fn(&Open, "OpenDocument.rs", &Raw)
			.expect("OpenDocument.rs parses");

	assert!(
		Found.iter().any(|Each| Each.Name == "sky://documents/open"),
		"the document open emit is read through the event table (got {} emits)",
		Found.len()
	);

	assert!(
		Found.iter().any(|Each| Each.Name == "sky://window/showTextDocument"),
		"the tuple-destructured LogSkyEmit channel is read through the helper's returned tuple (got {} emits)",
		Found.len()
	);
}

use std::path::PathBuf;

use ::DeriveChannel::Channel::Extract;
use ::DeriveSkyChannel::SkyChannel;
