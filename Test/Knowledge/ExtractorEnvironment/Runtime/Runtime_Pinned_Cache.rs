//! # Test::Knowledge::ExtractorEnvironment::Runtime::Runtime_Pinned_Cache: The pinned SideCar cache yields every key, sorted by architecture and

/// The pinned SideCar cache yields every key, sorted by architecture and
/// major, with the `v` prefix stripped.
#[test]
fn Fn() {
	let Text = crate::Support::Land::Fn("Element/SideCar/Cache.json");

	let Entries =
		RuntimeExtract::Fn(&Text, "Cache.json").expect("the cache is parsed");

	assert_eq!(Entries.len(), 45, "five architectures times nine majors");

	assert!(
		Entries
			.iter()
			.all(|Each| !Each.Arch.is_empty() && !Each.Version.is_empty()),
		"every cache key yields an architecture and version"
	);

	let mut Keys:Vec<(&str, u32)> =
		Entries.iter().map(|Each| (Each.Arch.as_str(), Each.Major)).collect();

	Keys.sort();

	Keys.dedup();

	assert_eq!(
		Keys.len(),
		Entries.len(),
		"each architecture/major pair is read once"
	);

	assert!(
		Entries.iter().all(|Each| !Each.Version.starts_with('v')),
		"the leading v is stripped from every version"
	);

	assert!(
		Entries.windows(2).all(|Pair| {
			let (Left, Right) = (&Pair[0], &Pair[1]);

			Left.Arch < Right.Arch
				|| (Left.Arch == Right.Arch && Left.Major < Right.Major)
		}),
		"entries are sorted by architecture then major"
	);

	assert!(
		Entries.iter().any(|Each| {
			Each.Arch == "aarch64-apple-darwin"
				&& Each.Major == 24
				&& Each.Version == "24.24.0"
		}),
		"the local architecture has a v24 entry"
	);

	assert!(
		Entries.iter().any(|Each| {
			Each.Arch == "x86_64-pc-windows-msvc"
				&& Each.Major == 16
				&& Each.Version == "16.20.2"
		}),
		"a different architecture is read from the same cache"
	);

	let Pinned = Resolve::Fn(&Entries, "24.22.3", "aarch64-apple-darwin")
		.expect("the requirement resolves");

	assert!(!Pinned.Satisfied, "a newer patch does not satisfy an exact pin");

	assert_eq!(Pinned.Actual.as_deref(), Some("24.24.0"));
}

use std::path::PathBuf;
use Derive::Channel::Extract as ChannelExtract;
use Derive::Command::Extract as CommandExtract;
use Derive::Define::Extract as DefineExtract;
use Derive::Diff::Extract as DiffExtract;
use Derive::Discard::Extract as DiscardExtract;
use Derive::Handler::Extract as HandlerExtract;
use Derive::Registration::Extract as RegistrationExtract;
use LibraryMaintain::Derive::Runtime::Extract as RuntimeExtract;
use LibraryMaintain::Derive::Runtime::Resolve;
use Derive::SkyChannel::Extract as SkyChannelExtract;
use Derive::Stub::Extract as StubExtract;
use LibraryMaintain::Derive::Track::Extract as TrackExtract;
use LibraryMaintain::Derive::Track::Project::Predicate;
