//! # CLI::Run: the one dispatcher
//!
//! ## Contract
//!
//! - `Fn(Verb:Option<Enum>) -> Type<()>`: dispatch each parsed verb to the
//!   context that owns it; `None` returns `Ok(())` without doing anything.
//! - `MUST` cover every `CLI::Verb::Enum` variant with a named arm (mechanism:
//!   exhaustive `match`).
//! - `MUST` map context errors into `Runtime::Error::Enum` (mechanism: `?` and
//!   `map_err`).
//! - Refuses a missing required flag with `Enum::Refused` (mechanism:
//!   `ok_or_else` in the arm).
//! - Refuses `Ask --Digest` without `--Element` and `--Kind`, a diverged
//!   `Verify` replay, a failed `Gate`, and `Legacy` without a command
//!   (mechanism: `Enum::Refused` from `match` / `Guard` / `ok_or_else`).
//!
//! ## Limits
//!
//! - Does not own verb behaviour; the context functions do. Arms still resolve
//!   the default `Target/Knowledge.redb` store path, print output and validate
//!   required options.
//! - Exits the process with status 1 instead of returning an error when
//!   `Codegen --Check` or `Template --Check` finds a difference.
//! - Prints a `Corpus` write failure to stderr and continues instead of failing
//!   the command.
//! - Does not validate subcommand arguments beyond clap; `--Digest` is checked
//!   here.
//!
//! Because: an exhaustive `match` over `CLI::Verb::Enum` means a new verb
//! cannot be parsed and then silently ignored.
//!
//! Implementation detail: `Read_File` and `Show_Record` are private helpers
//! used by `Fn` alone.

use crate::{CLI::Verb::Enum, Runtime::Error::Result::Type};

/// Read a UTF-8 text file, mapping the IO failure into the runtime error.
fn Read_File(
	Path:&std::path::Path,
) -> Result<String, crate::Runtime::Error::Enum> {

	std::fs::read_to_string(Path).map_err(crate::Runtime::Error::Enum::IO)
}

/// Read, parse, check and report one text record with its digest.
fn Show_Record<Item>(
	Path:&std::path::Path,

	What:&str,

	Parse:impl Fn(&str) -> Option<Item>,

	Check:impl Fn(&Item) -> Result<(), String>,

	Digest:impl Fn(&Item) -> String,
) -> crate::Runtime::Error::Result::Type<()> {

	let Text = Read_File(Path)?;

	let Parsed = Parse(&Text).ok_or_else(|| {
		crate::Runtime::Error::Enum::Refused(format!(
			"{What} text did not parse"
		))
	})?;

	Check(&Parsed).map_err(crate::Runtime::Error::Enum::Refused)?;

	crate::Runtime::Report::Line(
		Evidential::Word::Done,

		&[&Path.display().to_string(), &Digest(&Parsed)],
	);

	Ok(())
}

/// Dispatch one parsed verb to the context that owns it.
///
/// `None` returns `Ok(())` without doing anything. Exits the process with
/// status 1 when `Codegen --Check` or `Template --Check` finds a difference.
///
/// # Errors
///
/// Returns `Runtime::Error::Enum` from the selected context, a missing
/// required flag, or a refused gate, replay or digest check.
pub fn Fn(Verb:Option<Enum>) -> Type<()> {

	match Verb {
		Some(Enum::Explore { Store }) => Explore::Fn(Store),

		Some(Enum::Dispatch { Cap, Store }) => Dispatch::Fn(Cap, Store),

		Some(Enum::Review { Store }) => Review::Fn(Store),

		Some(Enum::Triage { Why, Store }) => Triage::Fn(Why, Store),

		Some(Enum::Eval { Out, Store }) => Eval::Fn(Out, Store),

		Some(Enum::Ignore { Motif, Why, Store }) => {
			Ignore::Fn(Motif, Why, Store)
		},

		Some(Enum::Promote { ID, Store }) => Promote::Fn(ID, Store),

		Some(Enum::Mine { Ledger, DryRun, Store }) => {
			Mine::Fn(Ledger, DryRun, Store)
		},

		Some(Enum::Corpus { Session, Out, Split, Store }) => {
			Corpus::Fn(Session, Out, Split, Store)
		},

		Some(Enum::Place { Store }) => Place::Fn(Store),

		Some(Enum::Pages { Variant, Store }) => Pages::Fn(Variant, Store),

		Some(Enum::Workaround { Store }) => Workaround::Fn(Store),

		Some(Enum::Claim { Element, From, Kind, Variant, All, Store }) => {
			Claim::Fn(Element, From, Kind, Variant, All, Store)
		},

		Some(Enum::Parse { At }) => Parse::Fn(At),

		Some(Enum::TypeCheck { Path, Fast, SkipLibCheck }) => {
			TypeCheck::Fn(Path, Fast, SkipLibCheck)
		},

		Some(Enum::Duplicates { Store }) => Duplicates::Fn(Store),

		Some(Enum::Publish { Element, Kind, At, Variant, Store }) => {
			Publish::Fn(Element, Kind, At, Variant, Store)
		},

		Some(Enum::Ask { Element, Kind, Digest, Store }) => {
			Ask::Fn(Element, Kind, Digest, Store)
		},

		Some(Enum::Tick { Facts, Store }) => Tick::Fn(Facts, Store),

		Some(Enum::Knowledge { Ingest, Store, Show }) => {
			Knowledge::Fn(Ingest, Store, Show)
		},

		Some(Enum::Resolve { Facts }) => Resolve::Fn(Facts),

		Some(Enum::Plan { Variant, Facts, Out, Check }) => {
			Plan::Fn(Variant, Facts, Out, Check)
		},

		Some(Enum::Receipt { Subject, Variant, Tree, Facts, Out, Show }) => {
			Receipt::Fn(Subject, Variant, Tree, Facts, Out, Show)
		},

		Some(Enum::Verify { A, B }) => Verify::Fn(A, B),

		Some(Enum::Reconcile { Plan, Receipt }) => Reconcile::Fn(Plan, Receipt),

		Some(Enum::Policy) => Policy::Fn(),

		Some(Enum::Scopes) => Scopes::Fn(),

		Some(Enum::Invocation { Path }) => Invocation::Fn(Path),

		Some(Enum::ReceiptFile { Path }) => ReceiptFile::Fn(Path),

		Some(Enum::Activation { Path }) => Activation::Fn(Path),

		Some(Enum::Declare { Path, All }) => Declare::Fn(Path, All),

		Some(Enum::Gate { Out }) => Gate::Fn(Out),

		Some(Enum::Census { Tree, Out, ByCrate }) => {
			Census::Fn(Tree, Out, ByCrate)
		},

		Some(Enum::Catalogue) => Catalogue::Fn(),

		Some(Enum::Manifest { Path }) => Manifest::Fn(Path),

		Some(Enum::Cell { Path }) => Cell::Fn(Path),

		Some(Enum::Provider { Path }) => Provider::Fn(Path),

		Some(Enum::Material { Path }) => Material::Fn(Path),

		Some(Enum::Assembly { Path }) => Assembly::Fn(Path),

		Some(Enum::Graph { Path }) => Graph::Fn(Path),

		Some(Enum::Dev) => Dev::Fn(),

		Some(Enum::Repository { Operation, DryRun, Name, Tree }) => {
			Repository::Fn(Operation, DryRun, Name, Tree)
		},

		Some(Enum::Update {
			Operation,
			Mode,
			Ecosystem,
			DryRun,
			Dangerous,
			Install,
		}) => Update::Fn(Operation, Mode, Ecosystem, DryRun, Dangerous, Install),

		Some(Enum::Format { Only, DryRun }) => Format::Fn(Only, DryRun),

		Some(Enum::Codegen { Operation, DryRun, Check }) => {
			Codegen::Fn(Operation, DryRun, Check)
		},

		Some(Enum::Documentation { Operation, Only, DryRun }) => {
			Documentation::Fn(Operation, Only, DryRun)
		},

		Some(Enum::Template { DryRun, Check, Out }) => {
			Template::Fn(DryRun, Check, Out)
		},

		Some(Enum::Derive {
			Source,
			Out,
			Revision,
			Type,
			Dependency,
			DryRun,
		}) => Derive::Fn(Source, Out, Revision, Type, Dependency, DryRun),

		Some(Enum::Script {
			Operation,
			Action,
			Name,
			Event,
			Property,
			DryRun,
		}) => Script::Fn(Operation, Action, Name, Event, Property, DryRun),

		Some(Enum::Release { Version, From, To, DryRun, Apply }) => {
			Release::Fn(Version, From, To, DryRun, Apply)
		},

		Some(Enum::Integration { Apply }) => Integration::Fn(Apply),

		Some(Enum::List { Fork, Org, DryRun }) => List::Fn(Fork, Org, DryRun),

		Some(Enum::Test { Check, DryRun, Telemetry, Target }) => {
			Test::Fn(Check, DryRun, Telemetry, Target)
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
			Transfer::Fn(
				Source,

				Destination,

				Repository,

				SourceOrg,

				DestinationOrg,

				DryRun,

				Apply,
			)
		},

		Some(Enum::Console { Store, Publish, Run }) => {
			Console::Fn(Store, Publish, Run)
		},

		Some(Enum::Debug) => Debug::Fn(),

		Some(Enum::Build { Argument }) => Build::Fn(Argument),

		Some(Enum::Infer { DryRun }) => crate::Build::Infer::CLI(DryRun),

		Some(Enum::Substitute { Service, DryRun }) => {
			Substitute::Fn(Service, DryRun)
		},

		Some(Enum::Run { Argument }) => Run::Fn(Argument),

		Some(Enum::Eliminate { Argument }) => Eliminate::Fn(Argument),

		Some(Enum::Container { Operation }) => Container::Fn(Operation),

		Some(Enum::Legacy { Command }) => Legacy::Fn(Command),

		None => Ok(()),
	}
}

pub mod Argument;

pub mod Activation;

pub mod Ask;

pub mod Assembly;

pub mod Build;

pub mod Catalogue;

pub mod Cell;

pub mod Census;

pub mod Claim;

pub mod Codegen;

pub mod Console;

pub mod Container;

pub mod Corpus;

pub mod Debug;

pub mod Declare;

pub mod Derive;

pub mod Dev;

pub mod Dispatch;

pub mod Documentation;

pub mod Duplicates;

pub mod Eliminate;

pub mod Eval;

pub mod Explore;

pub mod Format;

pub mod Gate;

pub mod Graph;

pub mod Ignore;

pub mod Integration;

pub mod Invocation;

pub mod Knowledge;

pub mod Legacy;

pub mod List;

pub mod Manifest;

pub mod Material;

pub mod Mine;

pub mod Pages;

pub mod Parse;

pub mod Place;

pub mod Plan;

pub mod Policy;

pub mod Promote;

pub mod Provider;

pub mod Publish;

pub mod Receipt;

pub mod ReceiptFile;

pub mod Reconcile;

pub mod Release;

pub mod Repository;

pub mod Resolve;

pub mod Review;

pub mod Run;

pub mod Scopes;

pub mod Script;

pub mod Substitute;

pub mod Template;

pub mod Test;

pub mod Tick;

pub mod Transfer;

pub mod Triage;

pub mod TypeCheck;

pub mod Update;

pub mod Verify;

pub mod Workaround;

pub mod Verb;
