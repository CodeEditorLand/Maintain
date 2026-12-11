//! # CLI::Run: the one dispatcher
//!
//! ## What this is
//!
//! One `match` over the verb enum, one arm per verb, each arm calling the
//! function the context that owns the verb exposes.
//!
//! ## Why it exists
//!
//! The dispatcher is exhaustive over `CLI::Verb::Enum`, so a new verb
//! cannot be parsed and then silently ignored. The arms hold no logic: they
//! resolve the Land root, load the policy where the verb reads one, and
//! hand the parsed values on.
//!
//! ## What it refuses
//!
//! - A second copy of a verb body: the work belongs to the context.
//! - An `if let`: a decision is a `match`, with a named `None` arm.
//! - A swallowed error: every arm returns `Runtime::Error::Result::Type`.

use crate::{
	CLI::Verb::Enum,
	Runtime::{Error::Result::Type, Root::Resolve},
};

/// Dispatch one parsed verb to the context that owns it.
pub fn Fn(Verb:Option<Enum>) -> Type<()> {
	match Verb {
		Some(Enum::Policy { Operation, Write, Out, Check }) => {
			let LandRoot = Resolve::Fn()?;

			let Operation = match Operation {
				Some(Chosen) => Chosen,

				None => crate::Policy::Verb::Enum::Show,
			};

			crate::Policy::Run::Fn(
				&LandRoot,
				Operation,
				Write,
				Out.as_deref(),
				Check,
			)
		},

		Some(Enum::Scopes) => {
			let LandRoot = Resolve::Fn()?;

			let Resolved = crate::Policy::Load::Fn(&LandRoot)?;

			crate::Policy::Scope::Show::Fn(&LandRoot, &Resolved, None)
		},

		Some(Enum::Repository { Operation, DryRun, Name, Tree }) => {
			let LandRoot = Resolve::Fn()?;

			// The operation acts on the repository the working directory is
			// in, unless `--Tree` asks for every repository below the root.
			// The policy is read from the Land root either way.
			let Scope = match Tree {
				true => LandRoot.clone(),

				false => {
					crate::Repository::Open::Fn(
						&std::env::current_dir()
							.map_err(crate::Runtime::Error::Enum::IO)?,
					)?
					.Path
				},
			};

			crate::Repository::Run::Fn(
				&Scope,
				Tree,
				Operation,
				DryRun,
				Name.as_deref(),
			)
		},

		Some(Enum::Update {
			Operation,
			Mode,
			Ecosystem,
			DryRun,
			Dangerous,
			Install,
		}) => {
			let LandRoot = Resolve::Fn()?;

			let mut Resolved = crate::Policy::Load::Fn(&LandRoot)?;

			match Mode {
				Some(Chosen) => Resolved.Mode = Chosen,

				None => {},
			}

			match Dangerous {
				true => Resolved.Dangerous.Dependents = true,

				false => {},
			}

			let Operation = match Operation {
				Some(Chosen) => Chosen,

				None => crate::Update::Verb::Enum::Apply,
			};

			crate::Update::Run::Fn(
				&LandRoot, &Resolved, Operation, Ecosystem, DryRun, Install,
			)
		},

		Some(Enum::Format { Only, DryRun }) => {
			let LandRoot = Resolve::Fn()?;

			crate::Format::Run::Fn(&LandRoot, Only, DryRun)
		},

		Some(Enum::Codegen { Operation, DryRun, Check }) => {
			let LandRoot = Resolve::Fn()?;

			let Changed =
				crate::Codegen::Run::Fn(&LandRoot, Operation, DryRun || Check)?;

			if Check && Changed {
				eprintln!(
					"codegen: the tree is not what the generator would write"
				);

				std::process::exit(1);
			}

			Ok(())
		},

		Some(Enum::Documentation { Operation, Only, DryRun }) => {
			let LandRoot = Resolve::Fn()?;

			let Operation = match Operation {
				Some(Chosen) => Chosen,

				None => crate::Documentation::Verb::Enum::Render,
			};

			crate::Documentation::Run::Fn(&LandRoot, Operation, &Only, DryRun)
		},

		Some(Enum::Derive {
			Source,
			Out,
			Revision,
			Type,
			Dependency,
			DryRun,
		}) => {
			let LandRoot = Resolve::Fn()?;

			crate::Derive::Run::Fn(
				&LandRoot,
				&Source,
				&Out,
				Revision.as_deref(),
				&Type,
				&Dependency,
				DryRun,
			)
		},

		Some(Enum::Script {
			Operation,
			Action,
			Name,
			Event,
			Property,
			DryRun,
		}) => {
			let LandRoot = Resolve::Fn()?;

			crate::Script::Run::Fn(
				&LandRoot,
				Operation,
				Action,
				Name.as_deref(),
				Event.as_deref(),
				&Property,
				DryRun,
			)
		},

		Some(Enum::Release { Version, From, To, DryRun, Apply }) => {
			let LandRoot = Resolve::Fn()?;

			crate::Release::Plan::Fn(
				&LandRoot,
				&Version,
				From.as_deref(),
				To.as_deref(),
				DryRun,
				Apply,
			)
		},

		Some(Enum::Integration { Apply }) => {
			let LandRoot = Resolve::Fn()?;

			crate::Integration::Plan::Fn(&LandRoot, Apply)
		},

		Some(Enum::List { Fork, Org, DryRun }) => {
			let LandRoot = Resolve::Fn()?;

			match Fork {
				true => crate::Inventory::Fork::Fn(&LandRoot, &Org, DryRun),

				false => {
					let Resolved = crate::Policy::Load::Fn(&LandRoot)?;

					crate::Inventory::Manifests::Fn(&LandRoot, &Resolved)
				},
			}
		},

		Some(Enum::Test { Check, DryRun, Telemetry, Target }) => {
			let LandRoot = Resolve::Fn()?;

			match Telemetry {
				true => crate::Test::Telemetry::Fn(&LandRoot, &Target, DryRun),

				false => crate::Test::Run::Fn(&LandRoot, Check, DryRun),
			}
		},

		Some(Enum::Transfer {
			Source,
			Destination,
			Repository,
			SourceOrg,
			DestinationOrg,
			DryRun,
			Apply,
		}) => {
			let LandRoot = Resolve::Fn()?;

			match Repository.is_empty() {
				false => {
					let DestinationOrg = DestinationOrg.unwrap_or_default();

					crate::Transfer::Repository::Fn(
						&LandRoot,
						&SourceOrg,
						&DestinationOrg,
						&Repository,
						DryRun || !Apply,
					)
				},

				true => {
					let Source = Source.unwrap_or_default();

					let Destination = Destination.unwrap_or_default();

					crate::Transfer::Copy::Fn(
						std::path::Path::new(&Source),
						std::path::Path::new(&Destination),
						DryRun,
						Apply,
					)
				},
			}
		},

		Some(Enum::Debug) => {
			let LandRoot = Resolve::Fn()?;

			crate::Debug::Dump::Fn(&LandRoot)
		},

		Some(Enum::Build { Argument }) => {
			crate::Build::CLI::Run::Fn(&Argument, Argument.Command.clone())
		},

		Some(Enum::Run { Argument }) => {
			crate::Run::CLI::Run::Fn(&Argument, Argument.Command.clone())
		},

		Some(Enum::Eliminate { Argument }) => {
			let Options = crate::Eliminate::Options::Struct {
				Path:Argument.Path,

				Glob:Argument.Glob,

				MaxSize:Argument.MaxSize,

				InlineComments:Argument.InlineComments,

				DryRun:Argument.DryRun,

				Verbose:Argument.Verbose,

				Reformat:Argument.Reformat,
			};

			crate::Eliminate::Run::Fn(&Options)
		},

		Some(Enum::Legacy { Command }) => {
			let LandRoot = Resolve::Fn()?;

			let (Program, Args) = match Command.split_first() {
				Some((Program, Args)) => (Program, Args),

				None => {
					return Err(crate::Runtime::Error::Enum::Refused(
						"legacy: name a command after `--`".to_string(),
					));
				},
			};

			let Borrowed:Vec<&str> =
				Args.iter().map(|Each| Each.as_str()).collect();

			let Done = crate::Runtime::Command::Run::Fn(
				Program, &Borrowed, &LandRoot,
			)?;

			print!("{}{}", Done.Stdout, Done.Stderr);

			match Done.Code {
				0 => Ok(()),

				Code => {
					Err(crate::Runtime::Error::Enum::Refused(format!(
						"legacy: {} exited {}",
						Program, Code
					)))
				},
			}
		},

		None => Ok(()),
	}
}

pub mod Argument;

pub mod Verb;
