//! # Test::Knowledge::ExtractorEnvironment::Extractor::Diff_Pinned_LinesDiffComputers: The pinned factory yields exactly its four selectable realizations through

/// The pinned factory yields exactly its four selectable realizations through
/// the `satisfies` wrapper.
#[test]
fn Fn() {
	let Text = crate::Support::Pinned::Fn(
		"vs/editor/common/diff/linesDiffComputers.ts",
	);

	let Records = DiffExtract::Derive::Fn::Fn(&Text, "linesDiffComputers.ts")
		.expect("the factory is extracted");

	let Names:Vec<&str> =
		Records.iter().map(|Each| Each.Name.as_str()).collect();

	assert_eq!(
		Names,
		vec![
			"getLegacy",
			"getDefault",
			"getAdvancedExternal",
			"getAdvancedWasm"
		],
		"the factory names four selectable realizations, in source order"
	);

	assert!(
		Records.iter().all(|Each| Each.Expression == "Arrow"),
		"every member is a thunk, so selection is deferred to the caller"
	);

	assert!(
		Text.contains("satisfies Record<string"),
		"the pinned initializer is wrapped in satisfies, which the extractor unwraps"
	);

	let Receipt =
		DiffExtract::Derive::Receipt::Fn(&Text, "linesDiffComputers.ts")
			.expect("the pass is counted");

	assert_eq!(Receipt.Candidate, 4);

	assert_eq!(Receipt.Recognized, 4);

	assert_eq!(Receipt.Unsupported, 0);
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
