//! # Test::Knowledge::ExtractorEnvironment::Extractor::Track_Pinned_Dispatcher: The pinned dispatcher and domain modules yield the ordered domains, the

/// The pinned dispatcher and domain modules yield the ordered domains, the
/// exact and prefix predicates of non-`match` `Matches` bodies, and the
/// `Other` form for an unclassified predicate.
#[test]
fn Fn() {
	let Root = crate::Support::Root::Fn().join(
		"../Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest",
	);

	let Domains =
		TrackExtract::Fn::Fn(&Root).expect("the dispatcher is extracted");

	assert_eq!(Domains.len(), 29, "the dispatcher tries 29 domains");

	assert_eq!(Domains[0].Name, "Shim");

	assert_eq!(Domains[1].Name, "FileSystem");

	assert_eq!(Domains[15].Name, "UserInterface");

	assert_eq!(Domains[16].Name, "WindowUI");

	assert_eq!(Domains[27].Name, "Authentication");

	assert_eq!(Domains[28].Name, "MainThread");

	// The Keybinding predicate resolves through
	// `EffectClaims::Claims("Keybinding")` (generated claims table), not a
	// literal `Exact("Keybinding.GetResolved")`; the operation arm is still
	// read from the match.
	assert!(
		Domains
			.iter()
			.find(|Each| Each.Name == "Keybinding")
			.expect("Keybinding is a domain")
			.Operation
			.contains(&"Keybinding.GetResolved".to_string())
	);

	assert_eq!(
		Domains
			.iter()
			.find(|Each| Each.Name == "FileWatcher")
			.expect("FileWatcher is a domain")
			.Operation
			.len(),
		7,
		"seven arms are implemented"
	);

	// `Matches` resolves through `EffectClaims::Claims("FileWatcher")`, so the
	// extractor sees no literal claims: every implemented arm is reported
	// `Unclaimed` and none `Unimplemented`.
	let Selection = TrackExtract::Compare::Fn(&Domains)
		.into_iter()
		.find(|Each| Each.Domain == "FileWatcher")
		.expect("FileWatcher has a selection");

	assert_eq!(
		Selection.Unimplemented.len(),
		0,
		"no literal claims are visible through the claims table"
	);

	assert_eq!(
		Selection.Unclaimed.len(),
		7,
		"every implemented FileWatcher arm is unclaimed through the claims \
		 table"
	);

	// `Matches` now resolves through `EffectClaims::Claims(...)` for every
	// domain, so no literal `Exact("$gitExec")` / `Prefix("grove:")` predicate
	// is visible; the claims table owns the predicate.
	let Git = Domains
		.iter()
		.find(|Each| Each.Name == "Git")
		.expect("Git is a domain");

	assert!(
		!Git.Predicate
			.iter()
			.any(|Each| matches!(Each, Predicate::Enum::Exact(_))),
		"a claims-table predicate is not a literal Exact"
	);

	assert!(
		!Domains
			.iter()
			.find(|Each| Each.Name == "Grove")
			.expect("Grove is a domain")
			.Predicate
			.iter()
			.any(|Each| matches!(Each, Predicate::Enum::Prefix(_))),
		"a claims-table predicate is not a literal Prefix"
	);

	// Documented limit: an unclassified form becomes `Other`, never a prefix.
	let Shim = Domains
		.iter()
		.find(|Each| Each.Name == "Shim")
		.expect("Shim is a domain");

	assert!(
		Shim.Predicate
			.iter()
			.any(|Each| matches!(Each, Predicate::Enum::Other(_))),
		"Gate::Enabled::Fn() is an unclassified predicate and becomes Other"
	);

	assert!(
		Shim.Predicate
			.iter()
			.all(|Each| !matches!(Each, Predicate::Enum::Prefix(_))),
		"an unclassified form is never guessed as a prefix"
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
