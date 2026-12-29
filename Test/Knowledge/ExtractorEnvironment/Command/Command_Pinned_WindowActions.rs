//! # Test::Knowledge::ExtractorEnvironment::Command::Command_Pinned_WindowActions: The pinned action module yields its command, menu contribution and the

/// The pinned action module yields its command, menu contribution and the
/// registrar calls its contract does not classify.
#[test]
fn Fn() {
	let Text = crate::Support::Pinned::Fn(
		"vs/workbench/browser/actions/windowActions.ts",
	);

	let Found = CommandExtract::Fn::Fn(&Text, "windowActions.ts")
		.expect("the module is extracted");

	let Command = "workbench.action.toggleConfirmBeforeClose";

	assert!(
		Found
			.Registration
			.iter()
			.any(|Each| Each.Kind == "Command" && Each.Command == Command),
		"the registration is read as a command"
	);

	assert!(
		Found.Contribution.iter().any(|Each| {
			Each.Menu == "MenubarFileMenu"
				&& Each.Command == Command
				&& Each.Group.as_deref() == Some("z_ConfirmClose")
		}),
		"the menu contribution keeps its group and its command apart"
	);

	assert!(
		Found.Contribution.iter().all(|Each| Each.Command != "z_ConfirmClose"),
		"a group name is never read as a command"
	);

	assert!(
		Found
			.Registration
			.iter()
			.all(|Each| { Each.Kind == "Command" || Each.Kind == "Alias" }),
		"every registration row comes from a classified registrar"
	);

	// Documented limit: registrar functions outside the three names are not
	// classified. A top-level member call lands in `Unresolved`, never in
	// `Registration`; the two keybinding rules in this file are surfaced
	// there rather than silently dropped.
	assert_eq!(
		Found
			.Unresolved
			.iter()
			.filter(|Each| {
				Each.as_str()
					== "KeybindingsRegistry.registerCommandAndKeybindingRule"
			})
			.count(),
		2,
		"both keybinding registrar calls are reported as unresolved"
	);

	assert!(
		Found.Unresolved.iter().any(|Each| {
			Each.contains("MenuRegistry.appendMenuItem")
				&& Each.contains("no resolvable command id")
		}),
		"the submenu entry without a command is reported as unresolved"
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
