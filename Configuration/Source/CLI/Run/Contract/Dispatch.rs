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
pub fn Fn(Verb: Option<CLIVerbEnumType>) -> ErrorResultType<()> {
	if Verb.is_some() {
		Hosted::Execution::Rayon::Ensure_Global(
			Hosted::Execution::Topology::Topology::Maintain().Rayon,
		);
	}

	match Verb {
		Some(CLIVerbEnumType::Explore { Store }) => Explore::Fn(Store),

		Some(CLIVerbEnumType::Dispatch { Cap, Store }) => {
			Dispatch::Fn(Cap, Store)
		},

		Some(CLIVerbEnumType::Review { Store }) => Review::Fn(Store),

		Some(CLIVerbEnumType::Triage { Why, Store }) => Triage::Fn(Why, Store),

		Some(CLIVerbEnumType::Eval { Out, Store }) => Eval::Fn(Out, Store),

		Some(CLIVerbEnumType::Ignore { Motif, Why, Store }) => {
			Ignore::Fn(Motif, Why, Store)
		},

		Some(CLIVerbEnumType::Promote { ID, Store }) => Promote::Fn(ID, Store),

		Some(CLIVerbEnumType::Mine { Ledger, DryRun, Store }) => {
			Mine::Fn(Ledger, DryRun, Store)
		},

		Some(CLIVerbEnumType::Corpus { Session, Out, Split, Store }) => {
			Corpus::Fn(Session, Out, Split, Store)
		},

		Some(CLIVerbEnumType::Place { Store }) => Place::Fn(Store),

		Some(CLIVerbEnumType::Pages { Variant, Store }) => {
			Pages::Fn(Variant, Store)
		},

		Some(CLIVerbEnumType::Workaround { Store }) => Workaround::Fn(Store),

		Some(CLIVerbEnumType::Claim {
			Element,
			From,
			Kind,
			Variant,
			All,
			Store,
		}) => Claim::Fn(Element, From, Kind, Variant, All, Store),

		Some(CLIVerbEnumType::Parse { At }) => Parse::Fn(At),

		Some(CLIVerbEnumType::TypeCheck { Path, Fast, SkipLibCheck }) => {
			TypeCheck::Fn(Path, Fast, SkipLibCheck)
		},

		Some(CLIVerbEnumType::Duplicates { Store }) => Duplicates::Fn(Store),

		Some(CLIVerbEnumType::Publish {
			Element,
			Kind,
			At,
			Variant,
			Store,
		}) => Publish::Fn(Element, Kind, At, Variant, Store),

		Some(CLIVerbEnumType::Ask { Element, Kind, Digest, Store }) => {
			Ask::Fn(Element, Kind, Digest, Store)
		},

		Some(CLIVerbEnumType::Tick { Facts, Store }) => Tick::Fn(Facts, Store),

		Some(CLIVerbEnumType::Knowledge { Ingest, Store, Show }) => {
			Knowledge::Fn(Ingest, Store, Show)
		},

		Some(CLIVerbEnumType::KnowledgeDCE {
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

		Some(CLIVerbEnumType::Provenance { Root, Check, JSON }) => {
			Provenance::Fn(Root, Check, JSON)
		},

		Some(CLIVerbEnumType::Resolve { Facts }) => Resolve::Fn(Facts),

		Some(CLIVerbEnumType::Plan { Variant, Facts, Out, Check }) => {
			Plan::Fn(Variant, Facts, Out, Check)
		},

		Some(CLIVerbEnumType::Receipt {
			Subject,
			Variant,
			Tree,
			Facts,
			Out,
			Show,
		}) => Receipt::Fn(Subject, Variant, Tree, Facts, Out, Show),

		Some(CLIVerbEnumType::Verify { A, B }) => Verify::Fn(A, B),

		Some(CLIVerbEnumType::Reconcile { Plan, Receipt }) => {
			Reconcile::Fn(Plan, Receipt)
		},

		Some(CLIVerbEnumType::Policy) => Policy::Fn(),

		Some(CLIVerbEnumType::Scopes) => Scopes::Fn(),

		Some(CLIVerbEnumType::Invocation { Path }) => Invocation::Fn(Path),

		Some(CLIVerbEnumType::ReceiptFile { Path }) => ReceiptFile::Fn(Path),

		Some(CLIVerbEnumType::Activation { Path }) => Activation::Fn(Path),

		Some(CLIVerbEnumType::Declare { Path, All }) => Declare::Fn(Path, All),

		Some(CLIVerbEnumType::Gate {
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
		}) => {
			Gate::Fn(
				Out, Changed, Affected, Owner, Generator, Shard, Plan, Full,
				Release, Outcomes, JSON, JSONL,
			)
		},

		Some(CLIVerbEnumType::Census { Tree, Out, ByCrate }) => {
			Census::Fn(Tree, Out, ByCrate)
		},

		Some(CLIVerbEnumType::Catalogue) => Catalogue::Fn(),

		Some(CLIVerbEnumType::Manifest { Path }) => Manifest::Fn(Path),

		Some(CLIVerbEnumType::Cell { Path }) => Cell::Fn(Path),

		Some(CLIVerbEnumType::Provider { Path }) => Provider::Fn(Path),

		Some(CLIVerbEnumType::Material { Path }) => Material::Fn(Path),

		Some(CLIVerbEnumType::Assembly { Path }) => Assembly::Fn(Path),

		Some(CLIVerbEnumType::Graph { Path }) => Graph::Fn(Path),

		Some(CLIVerbEnumType::Dev) => Dev::Fn(),

		Some(CLIVerbEnumType::Repository { Operation, DryRun, Name, Tree }) => {
			Repository::Fn(Operation, DryRun, Name, Tree)
		},

		Some(CLIVerbEnumType::Update {
			Operation,
			Mode,
			Ecosystem,
			DryRun,
			Dangerous,
			Install,
		}) => Update::Fn(Operation, Mode, Ecosystem, DryRun, Dangerous, Install),

		Some(CLIVerbEnumType::Format { Only, DryRun, Check }) => {
			Format::Fn(Only, DryRun, Check)
		},

		Some(CLIVerbEnumType::Icon {
			Variant,
			Flavor,
			Profile,
			Output,
			DryRun,
			Check,
		}) => Icon::Fn(Variant, Flavor, Profile, Output, DryRun, Check),

		Some(CLIVerbEnumType::Codegen { Operation, DryRun, Check }) => {
			Codegen::Fn(Operation, DryRun, Check)
		},

		Some(CLIVerbEnumType::Implementation { DryRun, Check }) => {
			Implementation::Fn(DryRun, Check)
		},

		Some(CLIVerbEnumType::Documentation {
			Operation,
			Only,
			DryRun,
			Full,
			Release,
		}) => Documentation::Fn(Operation, Only, DryRun, Full, Release),

		Some(CLIVerbEnumType::Template { DryRun, Check, Out }) => {
			Template::Fn(DryRun, Check, Out)
		},

		Some(CLIVerbEnumType::Manual { DryRun, Check }) => {
			Manual::Fn(DryRun, Check)
		},

		Some(CLIVerbEnumType::Regenerate {
			DryRun,
			Full,
			Release,
			Outcomes,
			JSON,
			JSONL,
		}) => Regenerate::Run::Fn(DryRun, Full, Release, Outcomes, JSON, JSONL),

		Some(CLIVerbEnumType::Derive {
			Source,
			Out,
			Revision,
			Type,
			Dependency,
			DryRun,
		}) => Derive::Fn(Source, Out, Revision, Type, Dependency, DryRun),

		Some(CLIVerbEnumType::Script {
			Operation,
			Action,
			Name,
			Event,
			Property,
			DryRun,
		}) => Script::Fn(Operation, Action, Name, Event, Property, DryRun),

		Some(CLIVerbEnumType::Release { Version, From, To, DryRun, Apply }) => {
			Release::Fn(Version, From, To, DryRun, Apply)
		},

		Some(CLIVerbEnumType::Integration { Apply }) => Integration::Fn(Apply),

		Some(CLIVerbEnumType::List { Fork, Org, DryRun }) => {
			List::Fn(Fork, Org, DryRun)
		},

		Some(CLIVerbEnumType::Test {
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

		Some(CLIVerbEnumType::Transfer {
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

		Some(CLIVerbEnumType::Console { Store, Publish, Run }) => {
			Console::Fn(Store, Publish, Run)
		},

		Some(CLIVerbEnumType::Debug) => Debug::Fn(),

		Some(CLIVerbEnumType::Build { Argument }) => Build::Fn(Argument),

		Some(CLIVerbEnumType::Infer { DryRun }) => {
			crate::Build::Driver::Infer::Fn(DryRun)
		},

		Some(CLIVerbEnumType::Substitute { Service, DryRun }) => {
			Substitute::Fn(Service, DryRun)
		},

		Some(CLIVerbEnumType::Run { Argument }) => Run::Fn(Argument),

		Some(CLIVerbEnumType::Watch { Port, Variant }) => {
			Watch::Fn(Port, Variant)
		},

		Some(CLIVerbEnumType::Serve { Root, Host, Port, Arguments }) => {
			Serve::Fn(Root, Host, Port, Arguments)
		},

		Some(CLIVerbEnumType::Eliminate { Argument }) => {
			Eliminate::Fn(Argument)
		},

		Some(CLIVerbEnumType::TelemetryStack { Operation }) => {
			TelemetryStack::Fn(Operation)
		},

		Some(CLIVerbEnumType::FactKeys { Check }) => FactKeys::Fn(Check),

		Some(CLIVerbEnumType::SourceInventory { Check }) => {
			SourceInventory::Fn(Check)
		},

		Some(CLIVerbEnumType::LanguageAssociations { Check }) => {
			LanguageAssociations::Fn(Check)
		},

		Some(CLIVerbEnumType::AssetTables { Check }) => AssetTables::Fn(Check),

		Some(CLIVerbEnumType::CommandWire { Check }) => CommandWire::Fn(Check),

		Some(CLIVerbEnumType::Ownership { Check, AcceptSizeBaseline }) => {
			Ownership::Fn(Check, AcceptSizeBaseline)
		},

		Some(CLIVerbEnumType::WorkspaceTopology { Check }) => {
			WorkspaceTopology::Fn(Check)
		},

		Some(CLIVerbEnumType::DecisionPolicy { Check }) => {
			DecisionPolicy::Fn(Check)
		},

		Some(CLIVerbEnumType::StateAuthority { Check }) => {
			StateAuthority::Fn(Check)
		},

		Some(CLIVerbEnumType::Facts { Check }) => Facts::Fn(Check),

		Some(CLIVerbEnumType::ContributionGraph { Operation }) => {
			ContributionGraph::Fn(Operation)
		},

		Some(CLIVerbEnumType::Derivations { Operation }) => {
			Derivations::Fn(Operation)
		},

		Some(CLIVerbEnumType::FeatureMatrix { Check }) => {
			FeatureMatrix::Fn(Check)
		},

		Some(CLIVerbEnumType::FeatureCore { Check }) => FeatureCore::Fn(Check),

		Some(CLIVerbEnumType::FeatureCoverage { Check }) => {
			FeatureCoverage::Fn(Check)
		},

		Some(CLIVerbEnumType::FeatureConformance { Check, AcceptBaseline }) => {
			FeatureConformance::Fn(Check, AcceptBaseline)
		},

		Some(CLIVerbEnumType::ServiceGraph {
			JSON,
			Out,
			Disabled,
			Sides,
			NoWitness,
			Root,
		}) => ServiceGraph::Fn(JSON, Out, Disabled, Sides, NoWitness, Root),

		Some(CLIVerbEnumType::Tools { Operation }) => {
			crate::Tools::Fn(Operation)
		},

		Some(CLIVerbEnumType::Clean {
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
					match ::ToolsCore::PruneIncremental::Parse_Bytes(&Text) {
						Ok(Bytes) => Some(Bytes),

						Err(Cause) => {
							eprintln!("error: {Cause}");

							std::process::exit(1);
						},
					}
				},

				None => None,
			};

			Clean::Fn(::ToolsCore::PruneIncremental::Options {
				Scope: Operation,
				Apply,
				Force,
				Keep,
				TargetDir,
				Profile,
				Budget,
				JSON,
			})
		},

		Some(CLIVerbEnumType::Validate {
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

		Some(CLIVerbEnumType::Legacy { Command }) => Legacy::Fn(Command),

		Some(CLIVerbEnumType::Performance {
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

use ::Generator::Runtime::Error::Result::ErrorResultType;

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
				FeatureCoverage,
				FeatureMatrix,
				Format,
				Icon,
				Implementation,
				KnowledgeDCE,
				LanguageAssociations,
				Manual,
				Ownership,
				Provenance,
				SourceInventory,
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
				Debug,
				Dev,
				Legacy,
				List,
				Policy,
				Scopes,
				TelemetryStack,
			},
		},
		Verb::CLIVerbEnumType,
	},
	Regenerate,
};
