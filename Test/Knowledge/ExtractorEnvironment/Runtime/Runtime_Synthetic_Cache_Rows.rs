//! # Test::Knowledge::ExtractorEnvironment::Runtime::Runtime_Synthetic_Cache_Rows: A synthetic cache shows the runtime extractor: each valid

use std::path::PathBuf;

use LibraryMaintain::Derive::{
	Channel::Extract as ChannelExtract,
	Command::Extract as CommandExtract,
	Define::Extract as DefineExtract,
	Diff::Extract as DiffExtract,
	Discard::Extract as DiscardExtract,
	Handler::Extract as HandlerExtract,
	Registration::Extract as RegistrationExtract,
	Runtime::{Extract as RuntimeExtract, Resolve},
	SkyChannel::Extract as SkyChannelExtract,
	Stub::Extract as StubExtract,
	Track::{Extract as TrackExtract, Project::Predicate},
};

/// A synthetic cache shows the runtime extractor: each valid
/// `<arch>/NODE/<major>` key becomes one entry, versions lose their leading
/// `v`, invalid keys are skipped, and entries sort by architecture then major.
#[test]
fn Fn() {
	let Text = r#"{"Entries":{
		"x86_64-pc-windows-msvc/NODE/16":"v16.20.2",
		"aarch64-apple-darwin/NODE/24":"v24.24.0",
		"aarch64-apple-darwin/NODE/16":"v16.20.2",
		"aarch64-apple-darwin/OTHER/18":"v18.20.8",
		"aarch64-apple-darwin/NODE/not-a-major":"v0.0.0",
		"aarch64-apple-darwin/NODE/20":24
	}}"#;

	let Entries = RuntimeExtract::Fn(Text, "Fixture.json")
		.expect("the fixture is parsed");

	assert_eq!(
		Entries.len(),
		3,
		"only the three valid string entries are read"
	);

	assert_eq!(
		Entries
			.iter()
			.map(|Each| {
				(Each.Arch.as_str(), Each.Major, Each.Version.as_str())
			})
			.collect::<Vec<_>>(),
		vec![
			("aarch64-apple-darwin", 16, "16.20.2"),
			("aarch64-apple-darwin", 24, "24.24.0"),
			("x86_64-pc-windows-msvc", 16, "16.20.2"),
		],
		"entries sort by architecture then major and the leading v is stripped"
	);

	let Pinned = Resolve::Fn(&Entries, "24.24.0", "aarch64-apple-darwin")
		.expect("the requirement resolves");

	assert!(Pinned.Satisfied, "an exact pin matches the cached version");

	assert_eq!(Pinned.Actual.as_deref(), Some("24.24.0"));
}
