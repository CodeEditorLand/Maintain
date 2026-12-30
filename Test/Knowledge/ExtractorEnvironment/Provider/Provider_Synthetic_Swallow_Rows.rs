//! # Test::Knowledge::ExtractorEnvironment::Provider::Provider_Synthetic_Swallow_Rows: A synthetic channel module shows the provider derivation: every

/// A synthetic channel module shows the provider derivation: every
/// `Route::Swallow` row becomes one active RendererMain provider whose digest
/// validates, and each maps to the swallow rule the Wind shim consumes.
#[test]
fn Fn() {
	let Root =
		TestSupport::Scratch::Dir::Fn("maintain-provider-swallow", "tree");

	let At = Root
		.join("Element/Common/Configuration/Source/Workbench/IPC/Channel.rs");

	std::fs::create_dir_all(At.parent().expect("parent"))
		.expect("scratch directory");

	std::fs::write(
		&At,
		concat!(
			"pub mod Route {\n",
			"	pub const Alias:&[(&str, &str)] = &[(\"localFilesystem\", \
			 \"file\")];\n",
			"	pub const Predicate:&[&str] = &[\"extensionHostStarter\"];\n",
			"	pub const Tier:&[(&str, &str)] = &[(\"file\", \"FileSystem\")];\n",
			"	pub const Swallow:&[(&str, &str, &str)] = &[\n",
			"		(\"statusbar:set\", \"Native\", \"Wind\"),\n",
			"		(\"telemetry:*\", \"Discard\", \"None\"),\n",
			"	];\n",
			"}\n",
		),
	)
	.expect("writes the fixture channel module");

	let Rows =
		DeriveChannel::Provider::Fn::Fn(&Root).expect("the provider rows derive");

	assert_eq!(Rows.len(), 2, "every swallow row becomes one provider row");

	for Each in &Rows {
		assert!(
			Store::Inventory::Provider::Validate(
				std::path::Path::new(""),
				Each
			)
			.is_ok(),
			"derived provider `{}` validates",
			Each.ID
		);
	}

	let Rules = Store::Inventory::Provider::Swallow_Rules::Fn(&Rows);

	assert_eq!(Rules.len(), Rows.len(), "every active row yields one rule");

	assert_eq!(
		Rules
			.iter()
			.find(|Each| Each.0 == "statusbar:set")
			.map(|Each| (Each.1.as_str(), Each.2.as_str())),
		Some(("SWALLOW", "Wind")),
		"a native row swallows to its owner"
	);

	assert_eq!(
		Rules
			.iter()
			.find(|Each| Each.0 == "telemetry:*")
			.map(|Each| (Each.1.as_str(), Each.2.as_str())),
		Some(("DISCARD", "None")),
		"a discard row drops the channel"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use std::path::PathBuf;

use ::DeriveChannel::{Channel::Extract as ChannelExtract, Stub::Extract as StubExtract};
use ::DeriveHandler::{Handler::Extract as HandlerExtract};
use ::DeriveSkyChannel::{SkyChannel::Extract as SkyChannelExtract};
use ::Derive::{Command::Extract as CommandExtract, Define::Extract as DefineExtract, Diff::Extract as DiffExtract, Registration::Extract as RegistrationExtract};
use ::DeriveDiscard::{Discard::Extract as DiscardExtract};
use ::DeriveRuntime::{Runtime::{Extract as RuntimeExtract, Resolve}};
use ::DeriveTrack::{Track::{Extract as TrackExtract, Project::Predicate}};
