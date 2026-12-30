//! # Update::Execution::Apply::Carry::Write: Apply one write, or record why it could not land.

/// Apply one write, or record why it could not land.
pub(crate) fn Fn(
	Ecosystem:&Kind::Enum,

	File:&Path,

	Section:&str,

	Name:&str,

	To:&str,

	Exact:bool,

	Out:&mut Outcome::Struct,
) -> Type<()> {
	match Ecosystem {
		Kind::Enum::Cargo => {
			let mut Manifest = M!(Take_Ok(Cargo::Fn(File), Manifest, _, {
				Out.Skipped.push(format!(
					"{}: not readable as a Cargo manifest",
					File.display()
				));

				return Ok(());
			}));

			let Entry = match Manifest.Entries.iter().find(|Entry| {
				Entry.Name.as_str() == Name && Entry.Section.as_str() == Section
			}) {
				Some(Entry) => Entry.clone(),

				None => {
					Out.Skipped.push(format!(
						"{}: entry vanished from {}",
						Name,
						File.display()
					));

					return Ok(());
				},
			};

			let Original = Cargo::Text::Fn(&Manifest);

			if !Cargo::SetVersion::Fn(&mut Manifest, &Entry, To, Exact) {
				Out.Skipped.push(format!(
					"{}: {} entry cannot be edited safely",
					Name,
					File.display()
				));

				return Ok(());
			}

			if Cargo::Write::Fn(&Manifest, &Original)? {
				Out.Written.push(format!(
					"{}: {} -> {}",
					File.display(),
					Name,
					To
				));
			}

			Ok(())
		},

		Kind::Enum::NPM => {
			let mut Package = M!(Take_Some_Or(NPM::Fn(File)?, Package, {
				Out.Skipped
					.push(format!("{}: not parseable as JSON", File.display()));

				return Ok(());
			}));

			if !NPM::SetVersion::Fn(&mut Package, Section, Name, To) {
				Out.Skipped.push(format!(
					"{}: not present in {}",
					Name,
					File.display()
				));

				return Ok(());
			}

			if NPM::Write::Fn(&Package)? {
				Out.Written.push(format!(
					"{}: {} -> {}",
					File.display(),
					Name,
					To
				));
			}

			Ok(())
		},

		Kind::Enum::Python => {
			Out.Skipped.push(format!(
				"{}: python has no version writer - report only",
				File.display()
			));

			Ok(())
		},
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::Type;
use ::Runtime::Command::Output;

use ::Manifest::{Cargo, Kind, NPM};
use crate::{
	Update::Planning::Plan::{Model::Action, Run::Outcome, Struct},
};
