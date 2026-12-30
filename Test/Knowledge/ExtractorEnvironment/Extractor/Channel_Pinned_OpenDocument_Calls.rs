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
			&::DeriveChannel::SkyEvent::Raw::Fn(&crate::Support::LandRoot::Fn())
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

use ::DeriveChannel::{Channel::Extract as ChannelExtract, Stub::Extract as StubExtract};
use ::DeriveHandler::{Handler::Extract as HandlerExtract};
use ::DeriveSkyChannel::{SkyChannel::Extract as SkyChannelExtract};
use ::Derive::{Command::Extract as CommandExtract, Define::Extract as DefineExtract, Diff::Extract as DiffExtract, Registration::Extract as RegistrationExtract};
use ::DeriveDiscard::{Discard::Extract as DiscardExtract};
use ::DeriveRuntime::{Runtime::{Extract as RuntimeExtract, Resolve}};
use ::DeriveTrack::{Track::{Extract as TrackExtract, Project::Predicate}};
