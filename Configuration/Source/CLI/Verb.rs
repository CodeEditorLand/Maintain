//! # CLI::Verb: every verb the binary understands
//!
//! ## Contract
//!
//! - `CLIVerbEnumType`: the closed set of maintenance verbs, one variant per
//!   command spelling (`Policy`, `Scopes`, `Repository`, `Update`, `Format`,
//!   `Codegen`, `Script`, `Release`, `Integration`, `List`, `Test`, `Transfer`,
//!   `Debug`, `Build`, `Run`, `Watch`, `Eliminate`, `Clean`, `Legacy`, and the
//!   remaining inspection and knowledge verbs).
//! - `MUST` write out every command spelling with `#[command(name = "...")]`
//!   and every value spelling with `#[value(name = "...")]` (mechanism:
//!   explicit attributes; no `rename_all`).
//! - `MUST` match this enum exhaustively in `CLI::Run::Contract::Dispatch::Fn`
//!   (mechanism: `match` without a wildcard).
//! - Refuses a lowercase or derived command spelling when clap parses the
//!   command line (mechanism: explicit `#[command(name = "...")]`).
//!
//! ## Limits
//!
//! - Does not dispatch or implement a verb; `CLI::Run::Contract::Dispatch::Fn`
//!   matches this enum and the contexts own the work.
//! - Every long flag is PascalCase except `--By-Crate`, which carries a hyphen.
//!
//! Because: one enum means a verb cannot be added to the parser and
//! forgotten by the dispatcher.

/// The maintenance verbs, one command seam at a time.
#[derive(Subcommand, Debug, Clone)]
pub enum CLIVerbEnumType {

	/// Print the resolved policy: mode, scope roots and chain length.
	#[command(name = "Policy")]
	Policy,

	/// List every manifest the policy lets the update pass see.
	#[command(name = "Scopes")]
	Scopes,

	/// Print the records captured by the development telemetry ring.
	#[command(name = "Dev")]
	Dev,

	/// Parse a graph file, validate it and print its digest.
	#[command(name = "Graph")]
	Graph {
		/// The graph text file to read; omit to inspect Maintain's own
		/// assembly graph.
		#[arg(long = "Path", alias = "path")]
		Path:Option<std::path::PathBuf>,
	},

	/// Parse an assembly file and print its digest.
	#[command(name = "Assembly")]
	Assembly {
		/// The assembly text file to read; omit to inspect Maintain's own
		/// assembly.
		#[arg(long = "Path", alias = "path")]
		Path:Option<std::path::PathBuf>,
	},

	/// Read a Factory expansion manifest, check it and print its digest.
	#[command(name = "Manifest")]
	Manifest {
		/// The manifest text file to read.
		#[arg(long = "Path", alias = "path")]
		Path:std::path::PathBuf,
	},

	/// Parse a cell file, check it and print its digest.
	#[command(name = "Cell")]
	Cell {
		/// The cell text file to read.
		#[arg(long = "Path", alias = "path")]
		Path:std::path::PathBuf,
	},

	/// Parse a provider file, check its qualification and print its operation.
	#[command(name = "Provider")]
	Provider {
		/// The provider text file to read.
		#[arg(long = "Path", alias = "path")]
		Path:std::path::PathBuf,
	},

	/// Parse a material file, check it and print its address.
	#[command(name = "Material")]
	Material {
		/// The material text file to read.
		#[arg(long = "Path", alias = "path")]
		Path:std::path::PathBuf,
	},

	/// Parse authored Error declarations and print their codes.
	#[command(name = "Declare")]
	Declare {
		/// The source file to read.
		#[arg(long = "Path", alias = "path")]
		Path:std::path::PathBuf,

		/// List every authored declaration, not only Error declarations.
		#[arg(long = "All", alias = "all")]
		All:bool,
	},

	/// Run the shared-model validation gates.
	#[command(name = "Gate")]
	Gate {
		/// Write the gate outcome lines to this file as well.
		#[arg(long = "Out", alias = "out")]
		Out:Option<std::path::PathBuf>,

		/// Select gates impacted by uncommitted changes in the Land tree and
		/// its nested submodules.
		#[arg(long = "Changed", alias = "changed")]
		Changed:bool,

		/// Select gates impacted by these changed files; repeatable and
		/// comma-separated, Land-root relative or absolute under the root.
		#[arg(long = "Affected", value_delimiter = ',', alias = "affected")]
		Affected:Vec<String>,

		/// Select gates owned by these `Registry::Owners` names; repeatable
		/// and comma-separated.
		#[arg(long = "Owner", value_delimiter = ',', alias = "owner")]
		Owner:Vec<String>,

		/// Select gates for these generation-ledger generator or derivation
		/// ids; repeatable and comma-separated.
		#[arg(long = "Generator", value_delimiter = ',', alias = "generator")]
		Generator:Vec<String>,

		/// Select gates for these `Store::Shard` names; repeatable and
		/// comma-separated.
		#[arg(long = "Shard", value_delimiter = ',', alias = "shard")]
		Shard:Vec<String>,

		/// Print the impact selection plan and run no gate.
		#[arg(long = "Plan", alias = "plan")]
		Plan:bool,

		/// Bypass every gate cache and run the complete gate matrix without
		/// narrowing.
		#[arg(long = "Full", alias = "full")]
		Full:bool,

		/// Release verification: bypass caches and run the complete gate matrix
		/// without narrowing.
		#[arg(long = "Release", alias = "release")]
		Release:bool,

		/// Print the shared verification outcomes ledger and savings summary.
		#[arg(long = "Outcomes", alias = "outcomes")]
		Outcomes:bool,

		/// Print the machine-readable JSON gate report.
		#[arg(long = "JSON", alias = "json")]
		JSON:bool,

		/// Print machine-readable JSON lines for the report and shared outcomes.
		#[arg(long = "JSONL", alias = "jsonl")]
		JSONL:bool,
	},

	/// Count Rust files, lines, tests and panic-prone tokens in the tree.
	#[command(name = "Census")]
	Census {
		/// The tree to walk; defaults to the current directory.
		#[arg(long = "Tree", visible_alias = "tree")]
		Tree:Option<std::path::PathBuf>,

		/// Write the census lines to this file as well.
		#[arg(long = "Out", alias = "out")]
		Out:Option<std::path::PathBuf>,

		/// Report one line per crate under Element/* and Substrate/*.
		#[arg(long = "By-Crate", alias = "by-crate")]
		ByCrate:bool,
	},

	/// Print every Division/Operation address in the Composite catalogue.
	#[command(name = "Catalogue")]
	Catalogue,

	/// Parse an activation file, check it and print its digest.
	#[command(name = "Activation")]
	Activation {
		/// The activation text file to read.
		#[arg(long = "Path", alias = "path")]
		Path:std::path::PathBuf,
	},

	/// Parse an activation receipt file, check it and print its digest.
	#[command(name = "ReceiptFile")]
	ReceiptFile {
		/// The receipt text file to read.
		#[arg(long = "Path", alias = "path")]
		Path:std::path::PathBuf,
	},

	/// Parse an invocation file, check it and print its digest.
	#[command(name = "Invocation")]
	Invocation {
		/// The invocation text file to read.
		#[arg(long = "Path", alias = "path")]
		Path:std::path::PathBuf,
	},

	/// Inspect or repair the git repositories of the tree.
	#[command(name = "Repository")]
	Repository {
		/// The repository operation to run.
		#[arg(value_enum)]
		Operation:Repository::Read::Command::Verb::CommandVerbEnum,

		/// Print the plan and change nothing.
		#[arg(long = "DryRun", aliases = ["dryrun", "dry-run"])]
		DryRun:bool,

		/// The branch an operation that takes one should use.
		#[arg(long = "Name", alias = "name")]
		Name:Option<String>,

		/// Act on every repository below the Land root, not just this one.
		#[arg(long = "Tree", visible_alias = "tree")]
		Tree:bool,
	},

	/// Plan, apply or inspect the dependency update of the tree.
	#[command(name = "Update")]
	Update {
		/// The update operation to run, or `Apply` when it is omitted.
		#[arg(value_enum)]
		Operation:Option<crate::Update::Contract::Verb::ContractVerbEnumType>,

		/// Which authority wins when the manifests disagree.
		#[arg(long = "Mode", value_enum, alias = "mode")]
		Mode:Option<crate::Policy::Mode::PolicyModeEnum>,

		/// Which ecosystem the plan covers, or all of them.
		#[arg(long = "Ecosystem", value_enum, alias = "ecosystem")]
		Ecosystem:Option<::Manifest::Kind::ManifestKindEnum>,

		/// Print the plan and change nothing.
		#[arg(long = "DryRun", aliases = ["dryrun", "dry-run"])]
		DryRun:bool,

		/// Let the plan write inside the vendored fork roots.
		#[arg(long = "Dangerous", alias = "dangerous")]
		Dangerous:bool,

		/// Install every tool the inventory names and this tree lacks.
		#[arg(long = "Install", alias = "install")]
		Install:bool,
	},

	/// Format the tree: line endings, Markdown tables and four programs.
	#[command(name = "Format")]
	Format {
		/// The passes to run, or every pass when it is omitted.
		#[arg(
			long = "Only",
			value_enum,
			value_delimiter = ',',
			alias = "only"
		)]
		Only:Option<Vec<::Format::Kind::FormatKindEnum>>,

		/// Print the per-pass target counts and change nothing.
		#[arg(long = "DryRun", aliases = ["dryrun", "dry-run"])]
		DryRun:bool,

		/// Verify the generated exclusion mirrors and change nothing; refuse stale
		/// `.prettierignore`, `rustfmt.toml` or `.vscode/settings.json` mirrors.
		#[arg(long = "Check", alias = "check")]
		Check:bool,
	},

	/// Generate the app icon set for one build variant from its Land-local SVG.
	#[command(name = "Icon")]
	Icon {
		/// The shell or flavour to resolve, e.g. `Mountain` or `RustOnly`.
		#[arg(long = "Variant", alias = "variant")]
		Variant:Option<String>,

		/// Flavour overlays (`RustOnly`, `NodeFirst`, `Full`, `Bundled`,
		/// `Reactor`), joined by `+`.
		#[arg(long = "Flavor", alias = "flavor")]
		Flavor:Option<String>,

		/// The generated profile whose descriptor supplies the icon when no
		/// `--Variant`/`--Flavor` is given, and the release environment while
		/// resolving an explicit variant.
		#[arg(long = "Profile", alias = "profile")]
		Profile:Option<String>,

		/// Write the generated set here instead of the default location.
		#[arg(long = "Output", alias = "output")]
		Output:Option<std::path::PathBuf>,

		/// Print the planned files and change nothing.
		#[arg(long = "DryRun", aliases = ["dryrun", "dry-run"])]
		DryRun:bool,

		/// Fail when the target files are not what the source renders.
		#[arg(long = "Check", alias = "check")]
		Check:bool,
	},

	/// Run one code generator over the tree.
	#[command(name = "Codegen")]
	Codegen {
		/// The generator to run.
		#[arg(value_enum)]
		Operation:crate::Codegen::Engine::Verb::Enum,

		/// Print what the generator would write and change nothing.
		#[arg(long = "DryRun", aliases = ["dryrun", "dry-run"])]
		DryRun:bool,

		/// Fail when the tree is not what the generator would write.
		#[arg(long = "Check", alias = "check")]
		Check:bool,
	},

	/// Build or verify the rustdoc tree of every Element.
	#[command(name = "Documentation")]
	Documentation {
		/// The documentation operation to run, or `Render` when it is omitted.
		#[arg(value_enum)]
		Operation:Option<::DocumentationCore::Verb::DocumentationVerb>,

		/// Restrict the pass to these trees; every tree when omitted.
		#[arg(long = "Only", value_delimiter = ',', alias = "only")]
		Only:Vec<String>,

		/// Print the plan and change nothing.
		#[arg(long = "DryRun", aliases = ["dryrun", "dry-run"])]
		DryRun:bool,

		/// Bypass the verification outcome cache and check every tree for `Verify`.
		#[arg(long = "Full", alias = "full")]
		Full:bool,

		/// Full release verification: bypass the cache and check every tree.
		#[arg(long = "Release", alias = "release")]
		Release:bool,
	},

	/// Render every Element's exported template into its Markdown index.
	#[command(name = "Template")]
	Template {
		/// Print the plan and change nothing.
		#[arg(long = "DryRun", aliases = ["dryrun", "dry-run"])]
		DryRun:bool,

		/// Fail when a rendered index differs from the file on disk.
		#[arg(long = "Check", alias = "check")]
		Check:bool,

		/// Write the rendered index to this path instead.
		#[arg(long = "Out", alias = "out")]
		Out:Option<std::path::PathBuf>,
	},

	/// Generate the build manual for every profile, flavor, shell and icon.
	#[command(name = "Manual")]
	Manual {
		/// Print the plan and change nothing.
		#[arg(long = "DryRun", aliases = ["dryrun", "dry-run"])]
		DryRun:bool,

		/// Fail when the generated manual differs from the build tables.
		#[arg(long = "Check", alias = "check")]
		Check:bool,
	},

	/// Regenerate every derived artifact in the post-hold order and gate it.
	#[command(name = "Regenerate")]
	Regenerate {
		/// Print the ordered stages, commands and expected states; change
		/// nothing.
		#[arg(long = "DryRun", aliases = ["dryrun", "dry-run"])]
		DryRun:bool,

		/// Bypass every checkpoint cache and run every regeneration stage
		/// without narrowing; verify documentation uncached.
		#[arg(long = "Full", alias = "full")]
		Full:bool,

		/// Release verification: bypass caches, run every stage and verify
		/// documentation uncached.
		#[arg(long = "Release", alias = "release")]
		Release:bool,

		/// Print the shared verification outcomes ledger and savings summary.
		#[arg(long = "Outcomes", alias = "outcomes")]
		Outcomes:bool,

		/// Print the machine-readable JSON regeneration report.
		#[arg(long = "JSON", alias = "json")]
		JSON:bool,

		/// Print machine-readable JSON lines for the report and shared outcomes.
		#[arg(long = "JSONL", alias = "jsonl")]
		JSONL:bool,
	},

	/// Project one upstream module into the behavioural IR a consumer reads.
	#[command(name = "Derive")]
	Derive {
		/// The source text to project, relative to the Land root.
		#[arg(long = "Source", alias = "source")]
		Source:String,

		/// The plan file to write, relative to the Land root.
		#[arg(long = "Out", alias = "out")]
		Out:String,

		/// The upstream revision to record, or `unknown`.
		#[arg(long = "Revision", alias = "revision")]
		Revision:Option<String>,

		/// The class to project.
		#[arg(long = "Type", default_value = "Position", alias = "type")]
		Type:String,

		/// An additional module and the type it contributes, written
		/// `path:Type`. Repeatable, and projected before the primary type's
		/// dependencies are resolved.
		#[arg(long = "Dependency", alias = "dependency")]
		Dependency:Vec<String>,

		/// Print the projection and write nothing.
		#[arg(long = "DryRun", aliases = ["dryrun", "dry-run"])]
		DryRun:bool,
	},

	/// Refresh the implementation-state ledger from the committed tables and
	/// facts.
	#[command(name = "Implementation")]
	Implementation {
		/// Print whether the ledger would change and write nothing.
		#[arg(long = "DryRun", aliases = ["dryrun", "dry-run"])]
		DryRun:bool,

		/// Fail when the committed ledger differs from a fresh derivation.
		#[arg(long = "Check", alias = "check")]
		Check:bool,
	},

	/// Run one environment or release script over the tree.
	#[command(name = "Script")]
	Script {
		/// The script to run.
		#[arg(value_enum)]
		Operation:crate::Script::Contract::Verb::ContractVerbEnumType,

		/// The `Profile` action to run, or `List` when it is omitted.
		#[arg(value_enum)]
		Action:Option<crate::Script::Contract::Action::ContractActionEnum>,

		/// The profile name `Show` and `Validate` read.
		#[arg(long = "Name", alias = "name")]
		Name:Option<String>,

		/// The event `Capture` records.
		#[arg(long = "Event", alias = "event")]
		Event:Option<String>,

		/// One `KEY=VALUE` property `Capture` records; repeatable.
		#[arg(long = "Property", value_name = "KEY=VALUE", alias = "property")]
		Property:Vec<String>,

		/// Print what the script would do and change nothing.
		#[arg(long = "DryRun", aliases = ["dryrun", "dry-run"])]
		DryRun:bool,
	},

	/// Plan or write a release: the version, its crates and its notes.
	#[command(name = "Release")]
	Release {
		/// The version to write into every manifest that states one.
		#[arg(long = "Version", alias = "version")]
		Version:String,

		/// The revision the changelog starts after.
		#[arg(long = "From", alias = "from")]
		From:Option<String>,

		/// The revision the changelog ends at, or `HEAD`.
		#[arg(long = "To", alias = "to")]
		To:Option<String>,

		/// Print the plan and change nothing.
		#[arg(long = "DryRun", aliases = ["dryrun", "dry-run"])]
		DryRun:bool,

		/// Write the version into every manifest that declares one.
		#[arg(long = "Apply", alias = "apply")]
		Apply:bool,
	},

	/// Print the branch state every integration decision reads.
	#[command(name = "Integration")]
	Integration {
		/// Ask for a merge: refused, because merges stay the owner's.
		#[arg(long = "Apply", alias = "apply")]
		Apply:bool,
	},

	/// List every crate and package with its name and version.
	#[command(name = "List")]
	List {
		/// List the organisation's live forks as a `REPOS_EXTRA` array.
		#[arg(long = "Fork", alias = "fork")]
		Fork:bool,

		/// The organisation to list forks from.
		#[arg(long = "Org", default_value = "CodeEditorLand", alias = "org")]
		Org:String,

		/// Print the query and change nothing.
		#[arg(long = "DryRun", aliases = ["dryrun", "dry-run"])]
		DryRun:bool,
	},

	/// Run the crate's tests, or scan built output for telemetry.
	#[command(name = "Test")]
	Test {
		/// Run `cargo check` instead of `cargo test`.
		#[arg(long = "Check", alias = "check")]
		Check:bool,

		/// Scan the release output for forbidden telemetry symbols.
		#[arg(long = "Telemetry", alias = "telemetry")]
		Telemetry:bool,

		/// A consumer to scan, or every consumer when omitted.
		#[arg(long = "Target", alias = "target")]
		Target:Vec<String>,

		/// Run one declarative scenario by built-in ID or TOML file path.
		#[arg(long = "Scenario", alias = "scenario")]
		Scenario:Option<String>,

		/// Emit the typed scenario JSON Schema artifact and run nothing.
		#[arg(long = "Scenario-Schema", alias = "scenario-schema")]
		Scenario_Schema:bool,

		/// Write the scenario report (and a produced plan report) to this
		/// path.
		#[arg(long = "Output", alias = "output")]
		Output:Option<std::path::PathBuf>,

		/// One scenario context override as `Key=Value`; repeatable.
		#[arg(long = "Scenario-Argument", alias = "scenario-argument")]
		Scenario_Argument:Vec<String>,

		/// Select tests impacted by uncommitted changes in the Land tree and
		/// its nested submodules.
		#[arg(long = "Changed", alias = "changed")]
		Changed:bool,

		/// Select tests impacted by these changed files; repeatable and
		/// comma-separated, Land-root relative or absolute under the root.
		#[arg(long = "Affected", value_delimiter = ',', alias = "affected")]
		Affected:Vec<String>,

		/// Select tests owned by these `Registry::Owners` names; repeatable
		/// and comma-separated.
		#[arg(long = "Owner", value_delimiter = ',', alias = "owner")]
		Owner:Vec<String>,

		/// Select tests for these generation-ledger generator or derivation
		/// ids; repeatable and comma-separated.
		#[arg(long = "Generator", value_delimiter = ',', alias = "generator")]
		Generator:Vec<String>,

		/// Select tests for these `Store::Shard` names; repeatable and
		/// comma-separated.
		#[arg(long = "Shard", value_delimiter = ',', alias = "shard")]
		Shard:Vec<String>,

		/// Run the complete Rust, vitest and TypeScript suites; never narrowed
		/// and never cached.
		#[arg(long = "Full", alias = "full")]
		Full:bool,

		/// Run the complete release suite; implies `--Full` and never caches.
		#[arg(long = "Release", alias = "release")]
		Release:bool,

		/// Print the test-impact selection plan and run no test.
		#[arg(long = "Plan", alias = "plan")]
		Plan:bool,

		/// Print the command and run nothing.
		#[arg(long = "DryRun", aliases = ["dryrun", "dry-run"])]
		DryRun:bool,
	},

	/// Fill the knowledge store from a fact, or show what it holds.
	#[command(name = "Knowledge")]
	Knowledge {
		/// The services fact to ingest.
		#[arg(long = "Ingest", alias = "ingest")]
		Ingest:Option<String>,

		/// The store path; defaults to Land's `Target/Knowledge.redb`.
		#[arg(long = "Store", alias = "store")]
		Store:Option<String>,

		/// Show what the store holds.
		#[arg(long = "Show", alias = "show")]
		Show:bool,
	},

	/// Generate, check or query the knowledge-driven DCE plan.
	#[command(name = "KnowledgeDCE")]
	KnowledgeDCE {
		/// Land root (default: repository root).
		#[arg(long = "Root", alias = "root")]
		Root:Option<std::path::PathBuf>,

		/// Verify freshness without writing anything.
		#[arg(long = "Check", alias = "check")]
		Check:bool,

		/// Print the machine-readable report.
		#[arg(long = "JSON", alias = "json")]
		JSON:bool,

		/// Print one profile's decision (tiers/defines/dead branches).
		#[arg(long = "Profile", alias = "profile")]
		Profile:Option<String>,

		/// Print one variant's decision (`<profile>+<Overlay>`).
		#[arg(long = "Variant", alias = "variant")]
		Variant:Option<String>,

		/// Skip the static DI service graph stage.
		#[arg(long = "NoServices", alias = "noservices")]
		NoServices:bool,

		/// Also write the plan JSON to this file.
		#[arg(long = "Out", alias = "out")]
		Out:Option<std::path::PathBuf>,
	},

	/// Derive, emit or check the feature x capability x knowledge matrix.
	#[command(name = "FeatureMatrix")]
	FeatureMatrix {
		/// Verify the committed matrix artifacts are fresh; write nothing.
		#[arg(long = "Check", alias = "check")]
		Check:bool,
	},

	/// Derive, emit or check the unified feature core, its per-profile
	/// snapshots and generated tables.
	#[command(name = "FeatureCore")]
	FeatureCore {
		/// Verify the committed core artifacts are fresh; write nothing.
		#[arg(long = "Check", alias = "check")]
		Check:bool,
	},

	/// Derive, emit or check the feature/capability taxonomy and per-profile
	/// coverage cells.
	#[command(name = "FeatureCoverage")]
	FeatureCoverage {
		/// Verify the committed coverage artifacts are fresh; write nothing.
		#[arg(long = "Check", alias = "check")]
		Check:bool,
	},

	/// Derive, emit or check the feature x strategy x flavor conformance matrix
	/// and behavior-loss baseline.
	#[command(name = "FeatureConformance")]
	FeatureConformance {
		/// Verify the committed matrix, report, certificate, invariants and
		/// baseline; write nothing.
		#[arg(long = "Check", alias = "check")]
		Check:bool,
		/// Explicitly accept the freshly derived matrix as the new
		/// behavior-loss baseline.
		#[arg(long = "AcceptBaseline", alias = "accept-baseline")]
		AcceptBaseline:bool,
	},

	/// Derive, emit or check the VS Code contribution graph projections.
	#[command(name = "ContributionGraph")]
	ContributionGraph {
		/// `Emit` writes the projections; `Check` verifies without writing.
		#[command(subcommand)]
		Operation:
			Option<crate::CLI::Run::Generate::ContributionGraph::Verb::ContributionGraphVerbEnum>,
	},

	/// List, emit or check every domain registered in the derivation catalog.
	#[command(name = "Derivations")]
	Derivations {
		/// `List` (default) prints the registry; `Emit` writes artifacts
		/// write-if-changed; `Check` reports stale or missing artifacts.
		#[command(subcommand)]
		Operation:Option<crate::CLI::Run::Generate::Derivations::Verb::DerivationsVerbEnum>,
	},

	/// Write or verify the generated-artifact provenance manifest.
	#[command(name = "Provenance")]
	Provenance {
		/// Land root (default: repository root).
		#[arg(long = "Root", alias = "root")]
		Root:Option<std::path::PathBuf>,

		/// Verify provenance metadata, headers and digests without writing.
		#[arg(long = "Check", alias = "check")]
		Check:bool,

		/// Print the machine-readable report.
		#[arg(long = "JSON", alias = "json")]
		JSON:bool,
	},

	/// Apply the declared build placements whose regime is active.
	#[command(name = "Place")]
	Place {
		/// The store path; defaults to Land's `Target/Knowledge.redb`.
		#[arg(long = "Store", alias = "store")]
		Store:Option<String>,
	},

	/// Build Sky and publish its Pages artefact: ask, poll, build, publish.
	#[command(name = "Pages")]
	Pages {
		/// The variant published with the artefact.
		#[arg(long = "Variant", default_value = "", alias = "variant")]
		Variant:String,

		/// The store path; defaults to Land's `Target/Knowledge.redb`.
		#[arg(long = "Store", alias = "store")]
		Store:Option<String>,
	},

	/// Declare the workaround rows Maintain authors into the store.
	#[command(name = "Workaround")]
	Workaround {
		/// The store path; defaults to Land's `Target/Knowledge.redb`.
		#[arg(long = "Store", alias = "store")]
		Store:Option<String>,
	},

	/// Declare what an Element needs before it can run.
	#[command(name = "Claim")]
	Claim {
		/// The Element that needs it.
		#[arg(long = "Element", alias = "element")]
		Element:Option<String>,

		/// The Element that must produce it.
		#[arg(long = "From", alias = "from")]
		From:Option<String>,

		/// What kind of artefact: Tree, Pages, File, Sidecar.
		#[arg(long = "Kind", default_value = "Tree", alias = "kind")]
		Kind:String,

		/// The variant it is needed for, or empty for any.
		#[arg(long = "Variant", default_value = "", alias = "variant")]
		Variant:String,

		/// Declare every declared claim into the store.
		#[arg(long = "All", alias = "all")]
		All:bool,

		/// The store path; defaults to Land's `Target/Knowledge.redb`.
		#[arg(long = "Store", alias = "store")]
		Store:Option<String>,
	},

	/// Summarise one source file: its declarations and imports.
	#[command(name = "Parse")]
	Parse {
		/// The file to read.
		#[arg(long = "At", alias = "at")]
		At:Option<String>,
	},

	/// Type-check a TypeScript file or project with the tsrs compiler.
	#[command(name = "TypeCheck")]
	TypeCheck {
		/// The file or project directory to check.
		#[arg(long = "Path", short = 'p', default_value = ".", alias = "path")]
		Path:std::path::PathBuf,

		/// Enable tsrs fast mode.
		#[arg(long = "Fast", alias = "fast")]
		Fast:bool,

		/// Skip type checking of declaration files.
		#[arg(long = "SkipLibCheck", aliases = ["skiplibcheck", "skip-lib-check"])]
		SkipLibCheck:bool,
	},

	/// Declare one artefact: digest the address and write the record.
	#[command(name = "Publish")]
	Publish {
		/// The Element that produced it.
		#[arg(long = "Element", alias = "element")]
		Element:Option<String>,

		/// What it is: Tree, Pages, File, Sidecar.
		#[arg(long = "Kind", default_value = "Tree", alias = "kind")]
		Kind:String,

		/// The tree-relative address of the artefact.
		#[arg(long = "At", alias = "at")]
		At:Option<String>,

		/// The product it belongs to, or empty for all of them.
		#[arg(long = "Variant", default_value = "", alias = "variant")]
		Variant:String,

		/// The store path; defaults to Land's `Target/Knowledge.redb`.
		#[arg(long = "Store", alias = "store")]
		Store:Option<String>,
	},

	/// Poll the store: what has been published, for one Element or all.
	#[command(name = "Ask")]
	Ask {
		/// Only this Element's artefacts.
		#[arg(long = "Element", alias = "element")]
		Element:Option<String>,

		/// Only this kind of artefact (`Tree`, `Pages`, `File`, `Sidecar`).
		#[arg(long = "Kind", alias = "kind")]
		Kind:Option<String>,

		/// Print one artefact's digest alone on the line, for a build to
		/// capture. Needs `--Element` and `--Kind`.
		#[arg(long = "Digest", alias = "digest")]
		Digest:bool,

		/// The store path; defaults to Land's `Target/Knowledge.redb`.
		#[arg(long = "Store", alias = "store")]
		Store:Option<String>,
	},

	/// Report digests claimed by more than one key: two names for one thing.
	#[command(name = "Duplicates")]
	Duplicates {
		/// The store path; defaults to Land's `Target/Knowledge.redb`.
		#[arg(long = "Store", alias = "store")]
		Store:Option<String>,
	},

	/// Run the automaton until the state stops moving.
	#[command(name = "Tick")]
	Tick {
		/// The fact each round consumes; omitted, the loop settles
		/// immediately.
		#[arg(long = "Facts", alias = "facts")]
		Facts:Option<String>,

		/// The store path; defaults to Land's `Target/Knowledge.redb`.
		#[arg(long = "Store", alias = "store")]
		Store:Option<String>,
	},

	/// Run the producer builds the claims say are needed, until they settle.
	#[command(name = "Dispatch")]
	Dispatch {
		/// How many evaluation rounds to allow.
		#[arg(long = "Cap", default_value_t = 8, alias = "cap")]
		Cap:u32,

		/// The store path; defaults to Land's `Target/Knowledge.redb`.
		#[arg(long = "Store", alias = "store")]
		Store:Option<String>,
	},

	/// Rank the node-side services a fact declares: the substitution queue.
	#[command(name = "Resolve")]
	Resolve {
		/// The services fact to resolve.
		#[arg(long = "Facts", alias = "facts")]
		Facts:Option<String>,
	},

	/// Freeze a resolution into an immutable plan for one variant.
	#[command(name = "Plan")]
	Plan {
		/// The variant this plan is for.
		#[arg(long = "Variant", default_value = "Server", alias = "variant")]
		Variant:String,

		/// The services fact to resolve into this plan.
		#[arg(long = "Facts", alias = "facts")]
		Facts:Option<String>,

		/// Where the plan is written.
		#[arg(long = "Out", alias = "out")]
		Out:Option<String>,

		/// Read the plan back and check its schema.
		#[arg(long = "Check", alias = "check")]
		Check:bool,
	},

	/// Record what a tree actually contains, as a receipt.
	#[command(name = "Receipt")]
	Receipt {
		/// What was observed.
		#[arg(long = "Subject", default_value = "tree", alias = "subject")]
		Subject:String,

		/// The variant the observation belongs to.
		#[arg(long = "Variant", default_value = "Server", alias = "variant")]
		Variant:String,

		/// The tree to observe.
		#[arg(long = "Tree", visible_alias = "tree")]
		Tree:Option<String>,

		/// A services fact: observe the services instead of the files.
		#[arg(long = "Facts", alias = "facts")]
		Facts:Option<String>,

		/// Where the receipt is written.
		#[arg(long = "Out", alias = "out")]
		Out:Option<String>,

		/// Read a receipt back and print what it recorded.
		#[arg(long = "Show", alias = "show")]
		Show:bool,
	},

	/// Compare two trees byte for byte: the replay gate.
	#[command(name = "Verify")]
	Verify {
		/// The first tree.
		#[arg(long = "A", alias = "a")]
		A:Option<String>,

		/// The second tree.
		#[arg(long = "B", alias = "b")]
		B:Option<String>,
	},

	/// Compare a plan with a receipt; the difference is the next requirement.
	#[command(name = "Reconcile")]
	Reconcile {
		/// The plan to compare.
		#[arg(long = "Plan", alias = "plan")]
		Plan:Option<String>,

		/// The receipt to compare.
		#[arg(long = "Receipt", alias = "receipt")]
		Receipt:Option<String>,
	},

	/// Copy a tree, or move a repository between organisations.
	#[command(name = "Transfer")]
	Transfer {
		/// The tree to copy from.
		#[arg(long = "Source", alias = "source")]
		Source:Option<String>,

		/// The tree to copy into.
		#[arg(long = "Destination", alias = "destination")]
		Destination:Option<String>,

		/// A repository to move between organisations (repeatable).
		#[arg(long = "Repo", alias = "repo")]
		Repository:Vec<String>,

		/// The organisation a moved repository leaves.
		#[arg(long = "SourceOrg", default_value = "CodeEditorLand", aliases = ["sourceorg", "source-org"])]
		SourceOrg:String,

		/// The organisation a moved repository joins.
		#[arg(long = "DestinationOrg", aliases = ["destinationorg", "destination-org"])]
		DestinationOrg:Option<String>,

		/// Print the plan and change nothing.
		#[arg(long = "DryRun", aliases = ["dryrun", "dry-run"])]
		DryRun:bool,

		/// Perform the copy or the move.
		#[arg(long = "Apply", alias = "apply")]
		Apply:bool,
	},

	/// Print the resolved policy, the repositories and the manifests.
	#[command(name = "Debug")]
	Debug,

	/// Run one loop round: compute the input digest and state hash, append a
	/// Round row.
	#[command(name = "Explore")]
	Explore {
		/// The store to read and write, or Target/Knowledge.redb under the
		/// Land root.
		#[arg(long = "Store", alias = "store")]
		Store:Option<String>,
	},

	/// Print the review worklist: proposed candidates and unclaimed mined
	/// motifs.
	#[command(name = "Review")]
	Review {
		/// The store to read, or Target/Knowledge.redb under the Land root.
		#[arg(long = "Store", alias = "store")]
		Store:Option<String>,
	},

	/// Run one miner round over the assembly port (begin -> derive -> gate ->
	/// measure -> apply -> settle -> retire).
	#[command(name = "Mine")]
	Mine {
		/// Append-only ledger file for the round; omitted, no ledger is
		/// written.
		#[arg(long = "Ledger", alias = "ledger")]
		Ledger:Option<String>,

		/// Print the round without proposing candidates, recording a turn or
		/// writing the ledger.
		#[arg(long = "DryRun", aliases = ["dryrun", "dry-run"])]
		DryRun:bool,

		/// The store to read and write, or Target/Knowledge.redb under the
		/// Land root.
		#[arg(long = "Store", alias = "store")]
		Store:Option<String>,
	},

	/// Evaluate a held-out split: no session on both sides, every eval session
	/// a contiguous turn chain with recorded digests.
	#[command(name = "Eval")]
	Eval {
		/// The directory holding Train.jsonl and Eval.jsonl; defaults to
		/// Target/Sessions under the Land root.
		#[arg(long = "Out", alias = "out")]
		Out:Option<String>,

		/// The store to read, or Target/Knowledge.redb under the Land root.
		#[arg(long = "Store", alias = "store")]
		Store:Option<String>,
	},

	/// Triage every unclaimed mined motif: record an `Ignore` decision for each
	/// and claim it.
	#[command(name = "Triage")]
	Triage {
		/// Why the unclaimed motifs are not fact kinds.
		#[arg(long = "Why", alias = "why")]
		Why:String,

		/// The store to read and write, or Target/Knowledge.redb under the
		/// Land root.
		#[arg(long = "Store", alias = "store")]
		Store:Option<String>,
	},

	/// Record an `Ignore` decision for a mined motif and claim it.
	#[command(name = "Ignore")]
	Ignore {
		/// The mined motif to ignore.
		Motif:String,

		/// Why the motif is not a fact kind.
		#[arg(long = "Why", alias = "why")]
		Why:String,

		/// The store to read and write, or Target/Knowledge.redb under the
		/// Land root.
		#[arg(long = "Store", alias = "store")]
		Store:Option<String>,
	},

	/// Promote an admitted `FactKind` candidate into a `FactKind` row and claim
	/// its mined motif.
	#[command(name = "Promote")]
	Promote {
		/// The admitted candidate id.
		ID:String,

		/// The store to read and write, or Target/Knowledge.redb under the
		/// Land root.
		#[arg(long = "Store", alias = "store")]
		Store:Option<String>,
	},

	/// Export recorded Console sessions as redacted JSONL (one file per
	/// session).
	#[command(name = "Corpus")]
	Corpus {
		/// One session to export; omitted, every session is exported.
		#[arg(long = "Session", alias = "session")]
		Session:Option<String>,

		/// The directory the JSONL files are written to; defaults to
		/// Target/Sessions under the Land root.
		#[arg(long = "Out", alias = "out")]
		Out:Option<String>,

		/// Deterministic held-out split: sessions whose id digest modulo this
		/// number is zero go to Eval.jsonl, the rest to Train.jsonl.
		#[arg(long = "Split", alias = "split")]
		Split:Option<u32>,

		/// The store to read, or Target/Knowledge.redb under the Land root.
		#[arg(long = "Store", alias = "store")]
		Store:Option<String>,
	},

	/// Live Console over the Knowledge store: query facts, rails, machines;
	/// insert machines; advance reducers as you develop.
	#[command(name = "Console")]
	Console {
		/// The store to read, or Target/Knowledge.redb under the Land root.
		#[arg(long = "Store", alias = "store")]
		Store:Option<String>,

		/// Project the ConsoleViewer container's files from the CLI, then
		/// exit. Never available inside the Console itself.
		#[arg(long = "Publish", alias = "publish")]
		Publish:bool,

		/// Build the ConsoleViewer image and start it with docker from the
		/// CLI, then exit. Never available inside the Console itself.
		#[arg(long = "Run", alias = "run")]
		Run:bool,
	},

	/// Build Land from a named profile, or from the configuration CLI.
	#[command(name = "Build")]
	Build {
		/// The build arguments, in the order the build parser declares them.
		#[command(flatten)]
		Argument:crate::CLI::Build::Argument::BuildArgumentRow,
	},

	/// Run the inference procedure (`Procedure/Infer`), or print its plan.
	#[command(name = "Infer")]
	Infer {
		/// Print the inferred plan and change nothing.
		#[arg(long = "DryRun", aliases = ["dryrun", "dry-run"])]
		DryRun:bool,
	},

	/// Run the substitution procedure (`Procedure/Substitute`) for one
	/// service.
	#[command(name = "Substitute")]
	Substitute {
		/// The service row key (`ID@Module`).
		#[arg(long = "Service", alias = "service")]
		Service:String,

		/// Print the substitution plan and change nothing.
		#[arg(long = "DryRun", aliases = ["dryrun", "dry-run"])]
		DryRun:bool,
	},

	/// Start the development server, or run its configuration CLI.
	#[command(name = "Run")]
	Run {
		/// The run arguments, in the order the run parser declares them.
		#[command(flatten)]
		Argument:crate::CLI::Run::Contract::Argument::ContractArgumentRow,
	},

	/// Run the Rest live provider: watch the workspace, rebuild changed owners
	/// and reload the Tauri dev page.
	#[command(name = "Watch")]
	Watch {
		/// Port of the live-reload endpoint (default `LiveReloadPort` or
		/// 8129).
		#[arg(long = "Port", alias = "port")]
		Port:Option<u16>,

		/// Sky shell variant the live loop builds (`Mountain` for the Tauri
		/// app).
		#[arg(long = "Variant", alias = "variant")]
		Variant:Option<String>,
	},

	/// Serve a browser-shell Rest tree as a read-only static HTTP host.
	#[command(name = "Serve")]
	Serve {
		/// The Rest tree root to serve; defaults to the current directory.
		#[arg(long = "Root", alias = "root")]
		Root:Option<std::path::PathBuf>,

		/// The interface to listen on; defaults to `127.0.0.1`.
		#[arg(long = "Host", alias = "host")]
		Host:Option<String>,

		/// The TCP port to listen on; defaults to `3000`.
		#[arg(long = "Port", alias = "port")]
		Port:Option<u16>,

		/// Launcher arguments parsed for `--host` and `--port`; every word
		/// after `--`.
		#[arg(last = true)]
		Arguments:Vec<String>,
	},

	/// Inline single-use Rust `let` bindings across a tree.
	#[command(name = "Eliminate")]
	Eliminate {
		/// The eliminate arguments, in the order the parser declares them.
		#[command(flatten)]
		Argument: ::CLIEliminate::CLIEliminateCLIEliminate,
	},

	/// Bring up, tear down or inspect the development telemetry stacks.
	#[command(name = "TelemetryStack")]
	TelemetryStack {
		/// The stack operation to run.
		#[arg(value_enum)]
		Operation: ::TelemetryStack::Verb::TelemetryStackVerbEnum,
	},

	/// Derive or check the fact-derived key tables.
	#[command(name = "FactKeys")]
	FactKeys {
		/// Fail when the committed key artifacts differ; write nothing.
		#[arg(long = "Check", alias = "check")]
		Check:bool,
	},

	/// Derive, publish or check the first-party source inventory.
	#[command(name = "SourceInventory")]
	SourceInventory {
		/// Fail when the published source-inventory rows differ from a fresh derivation; write nothing.
		#[arg(long = "Check", alias = "check")]
		Check:bool,
	},

	/// Derive or check the generated language-association tables.
	#[command(name = "LanguageAssociations")]
	LanguageAssociations {
		/// Fail when the committed language-association artifacts differ;
		/// write nothing.
		#[arg(long = "Check", alias = "check")]
		Check:bool,
	},

	/// Derive or check the generated static asset MIME and theme tables.
	#[command(name = "AssetTables")]
	AssetTables {
		/// Fail when the committed asset-table artifacts differ; write
		/// nothing.
		#[arg(long = "Check", alias = "check")]
		Check:bool,
	},

	/// Derive or check the generated typed command-wire module.
	#[command(name = "CommandWire")]
	CommandWire {
		/// Fail when the committed command-wire artifacts differ; write
		/// nothing.
		#[arg(long = "Check", alias = "check")]
		Check:bool,
	},

	/// Derive or check the generated artifact ownership map and size budgets.
	#[command(name = "Ownership")]
	Ownership {
		/// Fail when the committed ownership map or its projections differ or
		/// when the size budget gate fails; write nothing.
		#[arg(long = "Check", alias = "check")]
		Check:bool,

		/// Accept the current measured artifact/bundle/package/database/cache
		/// sizes as the new relative size-budget baseline.
		#[arg(long = "AcceptSizeBaseline", alias = "accept-size-baseline")]
		AcceptSizeBaseline:bool,
	},

	/// Derive or check the typed workspace topology projections and owned
	/// manifest sections.
	#[command(name = "WorkspaceTopology")]
	WorkspaceTopology {
		/// Fail when the committed workspace topology projections or owned
		/// manifest sections differ; write nothing.
		#[arg(long = "Check", alias = "check")]
		Check:bool,
	},

	/// Derive or check the generated decision policy (features, capabilities,
	/// profile capabilities and operation classes).
	#[command(name = "DecisionPolicy")]
	DecisionPolicy {
		/// Fail when the committed decision-policy artifacts differ or a
		/// decision is unclassified; write nothing.
		#[arg(long = "Check", alias = "check")]
		Check:bool,
	},

	/// Derive or check the generated single-authority state matrix.
	#[command(name = "StateAuthority")]
	StateAuthority {
		/// Fail when the committed state-authority projection differs; write
		/// nothing.
		#[arg(long = "Check", alias = "check")]
		Check:bool,
	},

	/// Regenerate or check the generated Rest fact tables before derivations.
	#[command(name = "Facts")]
	Facts {
		/// Fail when the committed fact tree is stale; write nothing.
		#[arg(long = "Check", alias = "check")]
		Check:bool,
	},

	/// Print the static service graph, or validate it.
	#[command(name = "ServiceGraph")]
	ServiceGraph {
		/// Print the machine-readable report instead of text.
		#[arg(long = "JSON", alias = "json")]
		JSON:bool,

		/// Also write the JSON report to this file.
		#[arg(long = "Out", alias = "out")]
		Out:Option<std::path::PathBuf>,

		/// Comma-separated disabled modules; print the impact of disabling
		/// them.
		#[arg(long = "Disabled", alias = "disabled", value_delimiter = ',')]
		Disabled:Vec<String>,

		/// Comma-separated reachable sides (browser, node, both); include the
		/// per-profile prune candidates view.
		#[arg(long = "Sides", alias = "sides", value_delimiter = ',')]
		Sides:Vec<String>,

		/// Skip the `Disable::Witness` impact warnings.
		#[arg(long = "NoWitness", aliases = ["nowitness", "no-witness"])]
		NoWitness:bool,

		/// The Land root to inspect; defaults to the repository root.
		#[arg(long = "Root", alias = "root")]
		Root:Option<std::path::PathBuf>,
	},

	/// Run the migrated Tauri/build/NLS tooling utilities.
	#[command(name = "Tools")]
	Tools {
		/// The tool operation to run.
		#[command(subcommand)]
		Operation:crate::Tools::Verb,
	},

	/// Reclaim stale Cargo incremental sessions, target temp entries or
	/// rebuildable caches (dry run by default).
	#[command(name = "Clean")]
	Clean {
		/// The cleanup scope to run; defaults to `Incremental`.
		#[arg(value_enum, default_value = "Incremental")]
		Operation: ::ToolsCore::PruneIncremental::Scope,

		/// Delete the selected entries instead of only reporting them.
		#[arg(long = "Apply", alias = "apply")]
		Apply:bool,

		/// Clean even while cargo/rustc/Maintain/Rest processes are running.
		#[arg(long = "Force", alias = "force")]
		Force:bool,

		/// Newest incremental sessions to keep per crate (at least 1).
		#[arg(long = "Keep", alias = "keep", default_value_t = 1)]
		Keep:usize,

		/// The target directory; defaults to `Target` under the Land root.
		#[arg(long = "TargetDir", alias = "target-dir")]
		TargetDir:Option<std::path::PathBuf>,

		/// Restrict incremental cleanup to one target profile (for example
		/// `debug`); refused for Temp, Cache and All.
		#[arg(long = "Profile", alias = "profile")]
		Profile:Option<String>,

		/// Whole-target footprint ceiling after cleanup: bytes or a suffix
		/// such as `120GiB`, `500MiB`, `64KiB`.
		#[arg(long = "Budget", alias = "budget")]
		Budget:Option<String>,

		/// Print one machine-readable JSON report (`land.maintain-clean/v1`).
		#[arg(long = "JSON", aliases = ["json"])]
		JSON:bool,
	},

	/// Run the static validation suite over the tree.
	#[command(name = "Validate")]
	Validate {
		/// Restrict the run to these validators; every validator when omitted.
		#[arg(long = "Only", value_delimiter = ',', alias = "only")]
		Only:Option<Vec<String>>,

		/// Treat warnings as failures.
		#[arg(long = "Strict", alias = "strict")]
		Strict:bool,

		/// Print the machine-readable report.
		#[arg(long = "JSON", alias = "json")]
		JSON:bool,

		/// Print only the final summary.
		#[arg(long = "Quiet", alias = "quiet")]
		Quiet:bool,

		/// Update the baseline instead of comparing.
		#[arg(long = "UpdateBaseline", aliases = ["updatebaseline", "update-baseline"])]
		UpdateBaseline:bool,

		/// The directory the suite reads.
		#[arg(long = "Dir", alias = "dir")]
		Directory:Option<String>,

		/// Maximum total bytes read by the suite.
		#[arg(long = "MaxTotalBytes", alias = "maxtotalbytes")]
		MaxTotalBytes:Option<String>,

		/// Maximum bytes read per file.
		#[arg(long = "MaxFileBytes", alias = "maxfilebytes")]
		MaxFileBytes:Option<String>,

		/// Require every validator to be present.
		#[arg(long = "Require", alias = "require")]
		Require:bool,

		/// Run in production mode.
		#[arg(long = "Production", alias = "production")]
		Production:bool,

		/// Select validators impacted by uncommitted changes in the Land tree
		/// and its nested submodules.
		#[arg(long = "Changed", alias = "changed")]
		Changed:bool,

		/// Select checks impacted by these changed files; repeatable and
		/// comma-separated, Land-root relative or absolute under the root.
		#[arg(long = "Affected", value_delimiter = ',', alias = "affected")]
		Affected:Vec<String>,

		/// Select checks owned by these `Registry::Owners` names; repeatable
		/// and comma-separated.
		#[arg(long = "Owner", value_delimiter = ',', alias = "owner")]
		Owner:Vec<String>,

		/// Select checks for these generation-ledger generator or derivation
		/// ids; repeatable and comma-separated.
		#[arg(long = "Generator", value_delimiter = ',', alias = "generator")]
		Generator:Vec<String>,

		/// Select checks for these `Store::Shard` names; repeatable and
		/// comma-separated.
		#[arg(long = "Shard", value_delimiter = ',', alias = "shard")]
		Shard:Vec<String>,

		/// Print the impact selection plan and run no validator.
		#[arg(long = "Plan", alias = "plan")]
		Plan:bool,

		/// Bypass the shared verification cache and run every validator without
		/// narrowing by impact selection.
		#[arg(long = "Full", alias = "full")]
		Full:bool,

		/// Release verification: bypass caches, run every validator and run
		/// uncached documentation verification.
		#[arg(long = "Release", alias = "release")]
		Release:bool,

		/// Print the shared verification outcomes ledger and savings summary.
		#[arg(long = "Outcomes", alias = "outcomes")]
		Outcomes:bool,

		/// Print machine-readable JSON lines for the report and shared outcomes.
		#[arg(long = "JSONL", alias = "jsonl")]
		JSONL:bool,
	},

	/// Record portable relative performance samples from existing traces and
	/// check budgets.
	#[command(name = "Performance")]
	Performance {
		/// Record one sample source as `Benchmark=Path`; repeatable. `size.*`
		/// rows read the size owner directly and need no path.
		#[arg(long = "Sample", alias = "sample")]
		Sample:Vec<String>,

		/// Read a human-readable baseline report export instead of the stored
		/// `performance/baseline` entry.
		#[arg(long = "Baseline", alias = "baseline")]
		Baseline:Option<std::path::PathBuf>,

		/// Also write a human-readable report export to this path; the gate
		/// reads the stored report.
		#[arg(long = "Output", alias = "output")]
		Output:Option<std::path::PathBuf>,

		/// Accept the measured samples as the new baseline.
		#[arg(long = "AcceptBaseline", alias = "accept-baseline")]
		AcceptBaseline:bool,

		/// Fail on meaningful relative regressions.
		#[arg(long = "Check", alias = "check")]
		Check:bool,

		/// Print the machine-readable catalog or report.
		#[arg(long = "JSON", alias = "json")]
		JSON:bool,

		/// Print the benchmark catalog and relative budgets; write nothing.
		#[arg(long = "Plan", alias = "plan")]
		Plan:bool,

		/// Build and store the unified metrics report from stage-trace --Sample paths.
		#[arg(long = "Metrics", alias = "metrics")]
		Metrics:bool,

		/// Accept the unified metrics report as the performance/metrics-baseline entry.
		#[arg(long = "MetricsBaseline", alias = "metrics-baseline")]
		MetricsBaseline:bool,

		/// Export the unified metrics report; a .jsonl path writes JSONL, otherwise JSON.
		#[arg(long = "MetricsOutput", alias = "metrics-output")]
		MetricsOutput:Option<std::path::PathBuf>,

		/// Print the catalog or report without writing reports or exports.
		#[arg(long = "DryRun", aliases = ["dryrun", "dry-run"])]
		DryRun:bool,
	},

	/// Run the environment-driven legacy build path.
	#[command(name = "Legacy")]
	Legacy {
		/// The external command to pass through; every word after `--`.
		#[arg(last = true)]
		Command:Vec<String>,
	},
}

use clap::Subcommand;
