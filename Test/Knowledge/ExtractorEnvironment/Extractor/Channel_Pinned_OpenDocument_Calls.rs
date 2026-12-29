//! # Test::Knowledge::ExtractorEnvironment::Extractor::Channel_Pinned_OpenDocument_Calls: The pinned document provider yields its call sites and their joined wires;

/// The pinned document provider yields its call sites and their joined wires;
/// the tuple-returning helper and the test module are recorded as blind spots.
#[test]
fn Fn() {
	let Text = crate::Support::Land::Fn(
		"Element/Mountain/Configuration/Source/Environment/Workspace/DocumentProvider/OpenDocument.rs",
	);

	let Calls = ChannelExtract::Call::Fn(&Text, "OpenDocument.rs")
		.expect("the pinned file parses");

	assert!(
		Calls.iter().any(|Each| {
			Each.Function == "OpenDocument" && Each.Variant == "DocumentsOpen"
		}),
		"the open emit inside OpenDocument is read"
	);

	assert_eq!(
		Calls.len(),
		1,
		"only the top-level function's direct call site is read"
	);

	// Documented limit: `Call` descends only into `Item::Fn` and `Item::Impl`
	// methods. `AlreadyOpenEvent` returns its call in a tuple expression and
	// the remaining two calls live in `#[cfg(test)] mod Test`; all three are
	// omitted from `Calls`.
	assert!(
		!Calls.iter().any(|Each| Each.Function == "AlreadyOpenEvent"),
		"the tuple-returning helper's call is not walked"
	);

	assert!(
		ChannelExtract::Closure::Fn(
			&LibraryMaintain::Codegen::Sync::Registry::SkyEvent::Raw::Fn(
				&crate::Support::LandRoot::Fn()
			)
			.expect("the event table reads"),
			&Calls
		)
		.iter()
		.any(|Each| {
			Each.Function == "OpenDocument"
				&& Each.Variant == "DocumentsOpen"
				&& Each.Wire == "sky://documents/open"
		}),
		"the variant joins to the wire the event table states"
	);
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
