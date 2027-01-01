//! # Test::Knowledge::ExtractorEnvironment::Provider::SkyChannel_TypeScript_Pinned_InstallDebug: The pinned Sky bridge yields its SkyEvent listeners through the event table.

/// The pinned Sky bridge yields its SkyEvent listeners through the event table.
#[test]
fn SkyChannel_TypeScript_Pinned_InstallDebug() {

	let Text = crate::Support::Land::Fn(
		"Element/Sky/Source/Function/Sky/Bridge/InstallDebug.ts",
	);

	let Events =
		::DeriveChannel::SkyEvent::Spelled::Fn(&crate::Support::LandRoot::Fn())
			.expect("the event table reads");

	let Found = SkyChannelExtract::Listen::TypeScript::Fn(
		&Text,

		"InstallDebug.ts",

		&Events,
	)
	.expect("the Sky module parses");

	assert!(
		Found.iter().any(|Each| Each.Name == "sky://debug/consoleAppend"),

		"the DebugConsoleAppend listener is read (got {} rows)",

		Found.len()
	);
}
