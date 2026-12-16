//! # Script::Run: the `Script` verb, one script over the whole tree
//!
//! ## What this is
//!
//! The dispatcher: the operation, the `Profile` action, the profile name,
//! the capture event and its properties, and the answer to whether this run
//! may touch the disk.
//!
//! ## Why it exists
//!
//! Six scripts ask six different questions about the same tree, and every
//! one of them needs the same two things: the root, and the answer to
//! whether this run may write. Putting the dispatch in one place means
//! `--DryRun` is honoured once for every script instead of being
//! re-implemented per script, and it means a new script is one arm the
//! compiler insists on rather than a second entry point.
//!
//! The profile selector is the one script that takes a second word, so its
//! action and name arrive here and every other arm ignores them. The
//! capture script takes an event and its properties for the same reason.
//!
//! ## What it refuses
//!
//! - Its own root: the caller resolves it, so every script reads the same one.
//! - A private dry run: every arm receives the flag and decides with it.
//! - A second spawn site: the arms reach programs through their own modules,
//!   which reach `Runtime::Command`.

use std::path::Path;

use crate::Runtime::Error::Result::Type;
use super::{Action, Capture, Clean, Environment, Marker, Profile, Sign, Verb};

/// Run one script operation over the tree.
pub fn Fn(
	LandRoot:&Path,

	Operation:Verb::Enum,

	Chosen:Option<Action::Enum>,

	Name:Option<&str>,

	Event:Option<&str>,

	Property:&[String],

	DryRun:bool,
) -> Type<()> {
	match Operation {
		Verb::Enum::Profile => {
			Profile::Fn(
				LandRoot,
				match Chosen {
					Some(Picked) => Picked,

					None => Action::Enum::List,
				},
				Name,
				DryRun,
			)
		},

		Verb::Enum::Environment => Environment::Fn(LandRoot, DryRun),

		Verb::Enum::Marker => Marker::Fn(LandRoot, DryRun),

		Verb::Enum::Clean => Clean::Fn(LandRoot, DryRun),

		Verb::Enum::Capture => Capture::Fn(LandRoot, Event, Property, DryRun),

		Verb::Enum::Sign => Sign::Fn(LandRoot, DryRun),
	}
}
