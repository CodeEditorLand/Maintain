//! # CLI::Run::Contract::Dispatch: the one dispatcher
//!
//! ## Contract
//!
//! - `Fn(Verb:Option<Enum>) -> Type<()>`: dispatch each parsed verb to the
//!   context that owns it; `None` returns `Ok(())` without doing anything.
//! - `MUST` cover every `CLI::Verb::Enum` variant with a named arm (mechanism:
//!   exhaustive `match`).
//! - `MUST` map context errors into `Generator::Runtime::Error::Enum`
//!   (mechanism: `?` and `map_err`).
//! - `MUST` initialize the process-wide Rayon pool once from
//!   `Hosted::Execution::Topology::Topology::Maintain().Rayon` when a verb is
//!   dispatched so every direct `par_iter` pass shares the memory-aware
//!   Maintain worker count (mechanism:
//!   `Hosted::Execution::Rayon::Ensure_Global`).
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
//! Implementation detail: `ReadFile::Fn` and `ShowRecord::Fn` are helpers in
//! `CLI::Run::Contract`; the handler leaves live under the `CLI::Run`
//! categories.

/// Dispatch one parsed verb to the context that owns it.
///
/// `None` returns `Ok(())` without doing anything. Exits the process with
/// status 1 when `Codegen --Check` or `Template --Check` finds a difference.
///
/// # Errors
///
/// Returns `Generator::Runtime::Error::Enum` from the selected context, a
/// missing required flag, or a refused gate, replay or digest check.
pub fn Fn(Verb:Option<Enum>) -> Type<()> {
	if Verb.is_some() {
		Hosted::Execution::Rayon::Ensure_Global(
			Hosted::Execution::Topology::Topology::Maintain().Rayon,
		);
	}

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

		Some(Enum::KnowledgeDCE {
			Root,
			Check,
			JSON,
			Profile,
			Variant,
			NoServices,
			Out,
		}) => {
			KnowledgeDCE::Fn(
				Root, Check, JSON, Profile, Variant, NoServices, Out,
			)
		},

		Some(Enum::Provenance { Root, Check, JSON }) => {
			Provenance::Fn(Root, Check, JSON)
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

		Some(Enum::Gate {
			Out,
			Changed,
			Affected,
			Owner,
			Generator,
			Shard,
			Plan,
			Full,
			Release,
			Outcomes,
			JSON,
			JSONL,
		}) => Gate::Fn(
			Out,
			Changed,
			Affected,
			Owner,
			Generator,
			Shard,
			Plan,
			Full,
			Release,
			Outcomes,
			JSON,
			JSONL,
		),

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

		Some(Enum::Icon {
			Variant,
			Flavor,
			Profile,
			Output,
			DryRun,
			Check,
		}) => Icon::Fn(Variant, Flavor, Profile, Output, DryRun, Check),

		Some(Enum::Codegen { Operation, DryRun, Check }) => {
			Codegen::Fn(Operation, DryRun, Check)
		},

		Some(Enum::Implementation { DryRun, Check }) => {
			Implementation::Fn(DryRun, Check)
		},

		Some(Enum::Documentation { Operation, Only, DryRun, Full, Release }) => {
			Documentation::Fn(Operation, Only, DryRun, Full, Release)
		},

		Some(Enum::Template { DryRun, Check, Out }) => {
			Template::Fn(DryRun, Check, Out)
		},

		Some(Enum::Manual { DryRun, Check }) => Manual::Fn(DryRun, Check),

		Some(Enum::Regenerate { DryRun, Full, Release, Outcomes, JSON, JSONL }) => {
			Regenerate::Run::Fn(DryRun, Full, Release, Outcomes, JSON, JSONL)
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

		Some(Enum::Test {
			Check,
			DryRun,
			Telemetry,
			Target,
			Scenario,
			Scenario_Schema,
			Output,
			Scenario_Argument,
			Changed,
			Affected,
			Owner,
			Generator,
			Shard,
			Full,
			Release,
			Plan,
		}) => {
			Test::Fn(
				Check,
				DryRun,
				Telemetry,
				Target,
				Scenario,
				Scenario_Schema,
				Output,
				Scenario_Argument,
				Changed,
				Affected,
				Owner,
				Generator,
				Shard,
				Full,
				Release,
				Plan,
			)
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

		Some(Enum::Infer { DryRun }) => crate::Build::Driver::Infer::Fn(DryRun),

		Some(Enum::Substitute { Service, DryRun }) => {
			Substitute::Fn(Service, DryRun)
		},

		Some(Enum::Run { Argument }) => Run::Fn(Argument),

		Some(Enum::Watch { Port, Variant }) => Watch::Fn(Port, Variant),

		Some(Enum::Serve { Root, Host, Port, Arguments }) => {
			Serve::Fn(Root, Host, Port, Arguments)
		},

		Some(Enum::Eliminate { Argument }) => Eliminate::Fn(Argument),

		Some(Enum::Container { Operation }) => Container::Fn(Operation),

		Some(Enum::FactKeys { Check }) => FactKeys::Fn(Check),

		Some(Enum::LanguageAssociations { Check }) => {
			LanguageAssociations::Fn(Check)
		},

		Some(Enum::AssetTables { Check }) => AssetTables::Fn(Check),

		Some(Enum::CommandWire { Check }) => CommandWire::Fn(Check),

		Some(Enum::Ownership { Check, AcceptSizeBaseline }) => {
			Ownership::Fn(Check, AcceptSizeBaseline)
		},

		Some(Enum::WorkspaceTopology { Check }) => WorkspaceTopology::Fn(Check),

		Some(Enum::DecisionPolicy { Check }) => DecisionPolicy::Fn(Check),

		Some(Enum::StateAuthority { Check }) => StateAuthority::Fn(Check),

		Some(Enum::Facts { Check }) => Facts::Fn(Check),

		Some(Enum::ContributionGraph { Operation }) => {
			ContributionGraph::Fn(Operation)
		},

		Some(Enum::Derivations { Operation }) => Derivations::Fn(Operation),

		Some(Enum::FeatureMatrix { Check }) => FeatureMatrix::Fn(Check),

		Some(Enum::FeatureCore { Check }) => FeatureCore::Fn(Check),

		Some(Enum::FeatureConformance { Check, AcceptBaseline }) => {
			FeatureConformance::Fn(Check, AcceptBaseline)
		},

		Some(Enum::ServiceGraph {
			JSON,
			Out,
			Disabled,
			Sides,
			NoWitness,
			Root,
		}) => ServiceGraph::Fn(JSON, Out, Disabled, Sides, NoWitness, Root),

		Some(Enum::Tools { Operation }) => crate::Tools::Fn(Operation),

		Some(Enum::Clean {
			Operation,
			Apply,
			Force,
			Keep,
			TargetDir,
			Profile,
			Budget,
			JSON,
		}) => {
			let Budget = match Budget {
				Some(Text) => {
					match crate::Tools::PruneIncremental::Parse_Bytes(&Text) {
						Ok(Bytes) => Some(Bytes),

						Err(Cause) => {
							eprintln!("error: {Cause}");

							std::process::exit(1);
						},
					}
				},

				None => None,
			};

			Clean::Fn(crate::Tools::PruneIncremental::Options {
				Scope:Operation,
				Apply,
				Force,
				Keep,
				TargetDir,
				Profile,
				Budget,
				JSON,
			})
		},

		Some(Enum::Validate {
			Only,
			Strict,
			JSON,
			Quiet,
			UpdateBaseline,
			Directory,
			MaxTotalBytes,
			MaxFileBytes,
			Require,
			Production,
			Changed,
			Affected,
			Owner,
			Generator,
			Shard,
			Plan,
			Full,
			Release,
			Outcomes,
			JSONL,
		}) => {
			crate::Validate::Command::Fn(
				Only,
				Strict,
				JSON,
				Quiet,
				UpdateBaseline,
				Directory,
				MaxTotalBytes,
				MaxFileBytes,
				Require,
				Production,
				Changed,
				Affected,
				Owner,
				Generator,
				Shard,
				Plan,
				Full,
				Release,
				Outcomes,
				JSONL,
			)
		},

		Some(Enum::Legacy { Command }) => Legacy::Fn(Command),

		Some(Enum::Performance {
			Sample,
			Baseline,
			Output,
			AcceptBaseline,
			Check,
			JSON,
			Plan,
			DryRun,
			Metrics,
			MetricsBaseline,
			MetricsOutput,
		}) => {
			crate::Performance::Command::Fn(
				Sample,
				Baseline,
				Output,
				AcceptBaseline,
				Check,
				JSON,
				Plan,
				DryRun,
				Metrics,
				MetricsBaseline,
				MetricsOutput,
			)
		},

		None => Ok(()),
	}
}

use ::Generator::Runtime::Error::Result::Type;

use crate::{
	CLI::{
		Run::{
			Generate::{
				AssetTables,
				Codegen,
				CommandWire,
				ContributionGraph,
				DecisionPolicy,
				Derivations,
				Derive,
				Documentation,
				Eliminate,
				FactKeys,
				Facts,
				FeatureConformance,
				FeatureCore,
				FeatureMatrix,
				Format,
				Icon,
				Implementation,
				KnowledgeDCE,
				LanguageAssociations,
				Manual,
				Ownership,
				Provenance,
				StateAuthority,
				Substitute,
				Template,
				TypeCheck,
				WorkspaceTopology,
			},
			Inspect::{
				Parser::{
					Activation,
					Assembly,
					Cell,
					Graph,
					Invocation,
					Manifest,
					Material,
					Provider,
				},
				Report::{
					Catalogue,
					Census,
					Declare,
					Gate,
					Parse,
					ServiceGraph,
				},
			},
			Knowledge::{
				Curation::{Ignore, Pages, Place, Promote, Review, Triage},
				Loop::{Corpus, Dispatch, Eval, Explore, Mine, Tick},
				Store::{
					Ask,
					Claim,
					Console,
					Duplicates,
					Knowledge,
					Publish,
					Workaround,
				},
			},
			Operations::{
				Integration,
				Release,
				Repository,
				Run,
				Script,
				Serve,
				Test,
				Transfer,
				Update,
				Watch,
			},
			Planning::{
				Plan,
				Receipt,
				ReceiptFile,
				Reconcile,
				Resolve,
				Verify,
			},
			Workspace::{
				Build,
				Clean,
				Container,
				Debug,
				Dev,
				Legacy,
				List,
				Policy,
				Scopes,
			},
		},
		Verb::Enum,
	},
	Regenerate,
};
