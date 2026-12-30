//! # Test::Knowledge::ExtractorEnvironment::Command::Command_Keybinding_Registrars_Are_Not_Read: Derive::Command::Extract Limits: it does not classify registrar functions

/// Derive::Command::Extract Limits: it does not classify registrar functions
/// outside `registerCommand` / `registerCommandAlias` / `appendMenuItem` and
/// does not resolve an identifier identity. `windowActions.ts` calls
/// `KeybindingsRegistry.registerCommandAndKeybindingRule` twice (lines 484 and
/// 494) with a `const` `id`; those calls are in `Unresolved` and no
/// `Registration` row names them.
#[test]
#[ignore = "Derive::Command::Extract Limits: registerCommandAndKeybindingRule is not classified"]
fn Fn() {
	assert!(
		CommandExtract::Fn::Fn(
			&crate::Support::Pinned::Fn(
				"vs/workbench/browser/actions/windowActions.ts"
			),
			"windowActions.ts"
		)
		.expect("the module is extracted")
		.Registration
		.iter()
		.any(|Each| {
			Each.Command
				== "workbench.action.quickOpenNavigateNextInRecentFilesPicker"
		}),
		"the keybinding rule's id would be read when the registrar is classified and the const resolved"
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
