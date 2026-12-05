//=============================================================================//
// File Path: Element/Maintain/Source/Function/Script/Run.rs
//=============================================================================//
// Module: Run
//
// Brief Description: The `script` verb: one script over the whole tree.
//
// WHY THIS EXISTS:
// ================
//
// Six scripts ask six different questions about the same tree, and every
// one of them needs the same two things: the root, and the answer to
// whether this run may touch the disk. Putting the dispatch in one place
// means `--dry-run` is honoured once for every script instead of being
// re-implemented per script, and it means a new script is one arm the
// compiler insists on rather than a second entry point.
//
// The profile selector is the one script that takes a second word, so its
// action and name arrive here and every other arm ignores them. The capture
// script takes an event and its properties for the same reason.
//
// WHAT IT REFUSES:
// ================
//
// - Its own root: the caller resolves it, so every script reads the same
//   one.
// - A private dry run: every arm receives the flag and decides with it.
// - A second spawn site: the arms reach programs through their own modules,
//   which reach `Function::Command`.
//=============================================================================//

use std::path::Path;

use crate::Interface::{
	Error::Result,
	Script::{Action::Action, Verb::Verb},
};

use super::{Capture, Clean, Environment, Marker, Profile, Sign};

/// Run one script operation over the tree.
pub fn Fn(
	LandRoot:&Path,
	Operation:Verb,
	Chosen:Option<Action>,
	Name:Option<&str>,
	Event:Option<&str>,
	Property:&[String],
	DryRun:bool,
) -> Result<()> {
	match Operation {
		Verb::Profile => Profile::Fn(
			LandRoot,
			match Chosen {
				Some(Picked) => Picked,

				None => Action::List,
			},
			Name,
			DryRun,
		),

		Verb::Environment => Environment::Fn(LandRoot, DryRun),

		Verb::Marker => Marker::Fn(LandRoot, DryRun),

		Verb::Clean => Clean::Fn(LandRoot, DryRun),

		Verb::Capture => Capture::Fn(LandRoot, Event, Property, DryRun),

		Verb::Sign => Sign::Fn(LandRoot, DryRun),
	}
}
