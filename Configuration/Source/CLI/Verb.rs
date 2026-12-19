//! # CLI::Verb: every verb the binary understands
//!
//! ## Contract
//!
//! - `Enum`: the closed set of maintenance verbs, one variant per command
//!   spelling (`Policy`, `Scopes`, `Repository`, `Update`, `Format`,
//!   `Codegen`, `Script`, `Release`, `Integration`, `List`, `Test`,
//!   `Transfer`, `Debug`, `Build`, `Run`, `Eliminate`, `Legacy`, and the
//!   remaining inspection and knowledge verbs).
//! - `MUST` write out every command spelling with `#[command(name = "...")]`
//!   and every value spelling with `#[value(name = "...")]` (mechanism:
//!   explicit attributes; no `rename_all`).
//! - `MUST` match this enum exhaustively in `CLI::Run::Fn` (mechanism:
//!   `match` without a wildcard).
//! - Refuses a lowercase or derived command spelling when clap parses the
//!   command line (mechanism: explicit `#[command(name = "...")]`).
//!
//! ## Limits
//!
//! - Does not dispatch or implement a verb; `CLI::Run::Fn` matches this enum
//!   and the contexts own the work.
//! - Every long flag is PascalCase except `--By-Crate`, which carries a
//!   hyphen.
//!
//! Because: one enum means a verb cannot be added to the parser and
//! forgotten by the dispatcher.

use clap::Subcommand;

/// The maintenance verbs, one command seam at a time.
#[derive(Subcommand, Debug, Clone)]
pub enum Enum {
	/// Print the resolved policy, or the schema generated from its types.
	#[command(name = "Policy")]
	Policy {
		/// The policy operation to run, or `Show` when it is omitted.
		#[arg(value_enum)]
		Operation:Option<crate::Policy::Verb::Enum>,

		/// Write the generated schema to the crate's tracked artifact.
		#[arg(long = "Write")]
		Write:bool,

		/// Write the generated schema to this path instead.
		#[arg(long = "Out")]
		Out:Option<std::path::PathBuf>,

		/// Fail when the tracked artifact differs from the generated schema.
		#[arg(long = "Check")]
		Check:bool,
	},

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
		#[arg(long = "Path")]
		Path:Option<std::path::PathBuf>,
	},

	/// Parse an assembly file and print its digest.
	#[command(name = "Assembly")]
	Assembly {
		/// The assembly text file to read; omit to inspect Maintain's own
		/// assembly.
		#[arg(long = "Path")]
		Path:Option<std::path::PathBuf>,
	},

	/// Read a Factory expansion manifest, check it and print its digest.
	#[command(name = "Manifest")]
	Manifest {
		/// The manifest text file to read.
		#[arg(long = "Path")]
		Path:std::path::PathBuf,
	},

	/// Parse a cell file, check it and print its digest.
	#[command(name = "Cell")]
	Cell {
		/// The cell text file to read.
		#[arg(long = "Path")]
		Path:std::path::PathBuf,
	},

	/// Parse a provider file, check its qualification and print its operation.
	#[command(name = "Provider")]
	Provider {
		/// The provider text file to read.
		#[arg(long = "Path")]
		Path:std::path::PathBuf,
	},

	/// Parse a material file, check it and print its address.
	#[command(name = "Material")]
	Material {
		/// The material text file to read.
		#[arg(long = "Path")]
		Path:std::path::PathBuf,
	},

	/// Parse authored Error declarations and print their codes.
	#[command(name = "Declare")]
	Declare {
		/// The source file to read.
		#[arg(long = "Path")]
		Path:std::path::PathBuf,

		/// List every authored declaration, not only Error declarations.
		#[arg(long = "All")]
		All:bool,
	},

	/// Run the shared-model validation gates.
	#[command(name = "Gate")]
	Gate {
		/// Write the gate outcome lines to this file as well.
		#[arg(long = "Out")]
		Out:Option<std::path::PathBuf>,
	},

	/// Count Rust files, lines, tests and panic-prone tokens in the tree.
	#[command(name = "Census")]
	Census {
		/// The tree to walk; defaults to the current directory.
		#[arg(long = "Tree")]
		Tree:Option<std::path::PathBuf>,

		/// Write the census lines to this file as well.
		#[arg(long = "Out")]
		Out:Option<std::path::PathBuf>,

		/// Report one line per crate under Element/* and Substrate/*.
		#[arg(long = "By-Crate")]
		ByCrate:bool,
	},

	/// Print every Division/Operation address in the Composite catalogue.
	#[command(name = "Catalogue")]
	Catalogue,

	/// Parse an activation file, check it and print its digest.
	#[command(name = "Activation")]
	Activation {
		/// The activation text file to read.
		#[arg(long = "Path")]
		Path:std::path::PathBuf,
	},

	/// Parse an activation receipt file, check it and print its digest.
	#[command(name = "ReceiptFile")]
	ReceiptFile {
		/// The receipt text file to read.
		#[arg(long = "Path")]
		Path:std::path::PathBuf,
	},

	/// Parse an invocation file, check it and print its digest.
	#[command(name = "Invocation")]
	Invocation {
		/// The invocation text file to read.
		#[arg(long = "Path")]
		Path:std::path::PathBuf,
	},

	/// Inspect or repair the git repositories of the tree.
	#[command(name = "Repository")]
	Repository {
		/// The repository operation to run.
		#[arg(value_enum)]
		Operation:crate::Repository::Verb::Enum,

		/// Print the plan and change nothing.
		#[arg(long = "DryRun")]
		DryRun:bool,

		/// The branch an operation that takes one should use.
		#[arg(long = "Name")]
		Name:Option<String>,

		/// Act on every repository below the Land root, not just this one.
		#[arg(long = "Tree")]
		Tree:bool,
	},

	/// Plan, apply or inspect the dependency update of the tree.
	#[command(name = "Update")]
	Update {
		/// The update operation to run, or `Apply` when it is omitted.
		#[arg(value_enum)]
		Operation:Option<crate::Update::Verb::Enum>,

		/// Which authority wins when the manifests disagree.
		#[arg(long = "Mode", value_enum)]
		Mode:Option<crate::Policy::Mode::Enum>,

		/// Which ecosystem the plan covers, or all of them.
		#[arg(long = "Ecosystem", value_enum)]
		Ecosystem:Option<crate::Manifest::Kind::Enum>,

		/// Print the plan and change nothing.
		#[arg(long = "DryRun")]
		DryRun:bool,

		/// Let the plan write inside the vendored fork roots.
		#[arg(long = "Dangerous")]
		Dangerous:bool,

		/// Install every tool the inventory names and this tree lacks.
		#[arg(long = "Install")]
		Install:bool,
	},

	/// Format the tree: line endings, Markdown tables and four programs.
	#[command(name = "Format")]
	Format {
		/// The passes to run, or every pass when it is omitted.
		#[arg(long = "Only", value_enum, value_delimiter = ',')]
		Only:Option<Vec<crate::Format::Kind::Enum>>,

		/// Print the per-pass target counts and change nothing.
		#[arg(long = "DryRun")]
		DryRun:bool,
	},

	/// Run one code generator over the tree.
	#[command(name = "Codegen")]
	Codegen {
		/// The generator to run.
		#[arg(value_enum)]
		Operation:crate::Codegen::Verb::Enum,

		/// Print what the generator would write and change nothing.
		#[arg(long = "DryRun")]
		DryRun:bool,

		/// Fail when the tree is not what the generator would write.
		#[arg(long = "Check")]
		Check:bool,
	},

	/// Build or verify the rustdoc tree of every Element.
	#[command(name = "Documentation")]
	Documentation {
		/// The documentation operation to run, or `Render` when it is omitted.
		#[arg(value_enum)]
		Operation:Option<crate::Documentation::Verb::Enum>,

		/// Restrict the pass to these trees; every tree when omitted.
		#[arg(long = "Only", value_delimiter = ',')]
		Only:Vec<String>,

		/// Print the plan and change nothing.
		#[arg(long = "DryRun")]
		DryRun:bool,
	},

	/// Render every Element's exported template into its Markdown index.
	#[command(name = "Template")]
	Template {
		/// Print the plan and change nothing.
		#[arg(long = "DryRun")]
		DryRun:bool,

		/// Fail when a rendered index differs from the file on disk.
		#[arg(long = "Check")]
		Check:bool,

		/// Write the rendered index to this path instead.
		#[arg(long = "Out")]
		Out:Option<std::path::PathBuf>,
	},

	/// Project one upstream module into the behavioural IR a consumer reads.
	#[command(name = "Derive")]
	Derive {
		/// The source text to project, relative to the Land root.
		#[arg(long = "Source")]
		Source:String,

		/// The plan file to write, relative to the Land root.
		#[arg(long = "Out")]
		Out:String,

		/// The upstream revision to record, or `unknown`.
		#[arg(long = "Revision")]
		Revision:Option<String>,

		/// The class to project.
		#[arg(long = "Type", default_value = "Position")]
		Type:String,

		/// An additional module and the type it contributes, written
		/// `path:Type`. Repeatable, and projected before the primary type's
		/// dependencies are resolved.
		#[arg(long = "Dependency")]
		Dependency:Vec<String>,

		/// Print the projection and write nothing.
		#[arg(long = "DryRun")]
		DryRun:bool,
	},

	/// Run one environment or release script over the tree.
	#[command(name = "Script")]
	Script {
		/// The script to run.
		#[arg(value_enum)]
		Operation:crate::Script::Verb::Enum,

		/// The `Profile` action to run, or `List` when it is omitted.
		#[arg(value_enum)]
		Action:Option<crate::Script::Action::Enum>,

		/// The profile name `Show` and `Validate` read.
		#[arg(long = "Name")]
		Name:Option<String>,

		/// The event `Capture` records.
		#[arg(long = "Event")]
		Event:Option<String>,

		/// One `KEY=VALUE` property `Capture` records; repeatable.
		#[arg(long = "Property", value_name = "KEY=VALUE")]
		Property:Vec<String>,

		/// Print what the script would do and change nothing.
		#[arg(long = "DryRun")]
		DryRun:bool,
	},

	/// Plan or write a release: the version, its crates and its notes.
	#[command(name = "Release")]
	Release {
		/// The version to write into every manifest that states one.
		#[arg(long = "Version")]
		Version:String,

		/// The revision the changelog starts after.
		#[arg(long = "From")]
		From:Option<String>,

		/// The revision the changelog ends at, or `HEAD`.
		#[arg(long = "To")]
		To:Option<String>,

		/// Print the plan and change nothing.
		#[arg(long = "DryRun")]
		DryRun:bool,

		/// Write the version into every manifest that declares one.
		#[arg(long = "Apply")]
		Apply:bool,
	},

	/// Print the branch state every integration decision reads.
	#[command(name = "Integration")]
	Integration {
		/// Ask for a merge: refused, because merges stay the owner's.
		#[arg(long = "Apply")]
		Apply:bool,
	},

	/// List every crate and package with its name and version.
	#[command(name = "List")]
	List {
		/// List the organisation's live forks as a `REPOS_EXTRA` array.
		#[arg(long = "Fork")]
		Fork:bool,

		/// The organisation to list forks from.
		#[arg(long = "Org", default_value = "CodeEditorLand")]
		Org:String,

		/// Print the query and change nothing.
		#[arg(long = "DryRun")]
		DryRun:bool,
	},

	/// Run the crate's tests, or scan built output for telemetry.
	#[command(name = "Test")]
	Test {
		/// Run `cargo check` instead of `cargo test`.
		#[arg(long = "Check")]
		Check:bool,

		/// Scan the release output for forbidden telemetry symbols.
		#[arg(long = "Telemetry")]
		Telemetry:bool,

		/// A consumer to scan, or every consumer when omitted.
		#[arg(long = "Target")]
		Target:Vec<String>,

		/// Print the command and run nothing.
		#[arg(long = "DryRun")]
		DryRun:bool,
	},

	/// Fill the knowledge store from a fact, or show what it holds.
	#[command(name = "Knowledge")]
	Knowledge {
		/// The services fact to ingest.
		#[arg(long = "Ingest")]
		Ingest:Option<String>,

		/// The store path; defaults to Land's `Target/Knowledge.redb`.
		#[arg(long = "Store")]
		Store:Option<String>,

		/// Show what the store holds.
		#[arg(long = "Show")]
		Show:bool,
	},

	/// Apply the declared build placements whose regime is active.
	#[command(name = "Place")]
	Place {
		/// The store path; defaults to Land's `Target/Knowledge.redb`.
		#[arg(long = "Store")]
		Store:Option<String>,
	},

	/// Build Sky and publish its Pages artefact: ask, poll, build, publish.
	#[command(name = "Pages")]
	Pages {
		/// The variant published with the artefact.
		#[arg(long = "Variant", default_value = "")]
		Variant:String,

		/// The store path; defaults to Land's `Target/Knowledge.redb`.
		#[arg(long = "Store")]
		Store:Option<String>,
	},

	/// Declare the workaround rows Maintain authors into the store.
	#[command(name = "Workaround")]
	Workaround {
		/// The store path; defaults to Land's `Target/Knowledge.redb`.
		#[arg(long = "Store")]
		Store:Option<String>,
	},

	/// Declare what an Element needs before it can run.
	#[command(name = "Claim")]
	Claim {
		/// The Element that needs it.
		#[arg(long = "Element")]
		Element:Option<String>,

		/// The Element that must produce it.
		#[arg(long = "From")]
		From:Option<String>,

		/// What kind of artefact: Tree, Pages, File, Sidecar.
		#[arg(long = "Kind", default_value = "Tree")]
		Kind:String,

		/// The variant it is needed for, or empty for any.
		#[arg(long = "Variant", default_value = "")]
		Variant:String,

		/// Declare every declared claim into the store.
		#[arg(long = "All")]
		All:bool,

		/// The store path; defaults to Land's `Target/Knowledge.redb`.
		#[arg(long = "Store")]
		Store:Option<String>,
	},

	/// Summarise one source file: its declarations and imports.
	#[command(name = "Parse")]
	Parse {
		/// The file to read.
		#[arg(long = "At")]
		At:Option<String>,
	},

	/// Type-check a TypeScript file or project with the tsrs compiler.
	#[command(name = "TypeCheck")]
	TypeCheck {
		/// The file or project directory to check.
		#[arg(long = "Path", short = 'p', default_value = ".")]
		Path:std::path::PathBuf,

		/// Enable tsrs fast mode.
		#[arg(long = "Fast")]
		Fast:bool,

		/// Skip type checking of declaration files.
		#[arg(long = "SkipLibCheck")]
		SkipLibCheck:bool,
	},

	/// Declare one artefact: digest the address and write the record.
	#[command(name = "Publish")]
	Publish {
		/// The Element that produced it.
		#[arg(long = "Element")]
		Element:Option<String>,

		/// What it is: Tree, Pages, File, Sidecar.
		#[arg(long = "Kind", default_value = "Tree")]
		Kind:String,

		/// The tree-relative address of the artefact.
		#[arg(long = "At")]
		At:Option<String>,

		/// The product it belongs to, or empty for all of them.
		#[arg(long = "Variant", default_value = "")]
		Variant:String,

		/// The store path; defaults to Land's `Target/Knowledge.redb`.
		#[arg(long = "Store")]
		Store:Option<String>,
	},

	/// Poll the store: what has been published, for one Element or all.
	#[command(name = "Ask")]
	Ask {
		/// Only this Element's artefacts.
		#[arg(long = "Element")]
		Element:Option<String>,

		/// Only this kind of artefact (`Tree`, `Pages`, `File`, `Sidecar`).
		#[arg(long = "Kind")]
		Kind:Option<String>,

		/// Print one artefact's digest alone on the line, for a build to
		/// capture. Needs `--Element` and `--Kind`.
		#[arg(long = "Digest")]
		Digest:bool,

		/// The store path; defaults to Land's `Target/Knowledge.redb`.
		#[arg(long = "Store")]
		Store:Option<String>,
	},

	/// Report digests claimed by more than one key: two names for one thing.
	#[command(name = "Duplicates")]
	Duplicates {
		/// The store path; defaults to Land's `Target/Knowledge.redb`.
		#[arg(long = "Store")]
		Store:Option<String>,
	},

	/// Run the automaton until the state stops moving.
	#[command(name = "Tick")]
	Tick {
		/// The fact each round consumes; omitted, the loop settles
		/// immediately.
		#[arg(long = "Facts")]
		Facts:Option<String>,

		/// The store path; defaults to Land's `Target/Knowledge.redb`.
		#[arg(long = "Store")]
		Store:Option<String>,
	},

	/// Run the producer builds the claims say are needed, until they settle.
	#[command(name = "Dispatch")]
	Dispatch {
		/// How many evaluation rounds to allow.
		#[arg(long = "Cap", default_value_t = 8)]
		Cap:u32,

		/// The store path; defaults to Land's `Target/Knowledge.redb`.
		#[arg(long = "Store")]
		Store:Option<String>,
	},

	/// Rank the node-side services a fact declares: the substitution queue.
	#[command(name = "Resolve")]
	Resolve {
		/// The services fact to resolve.
		#[arg(long = "Facts")]
		Facts:Option<String>,
	},

	/// Freeze a resolution into an immutable plan for one variant.
	#[command(name = "Plan")]
	Plan {
		/// The variant this plan is for.
		#[arg(long = "Variant", default_value = "Server")]
		Variant:String,

		/// The services fact to resolve into this plan.
		#[arg(long = "Facts")]
		Facts:Option<String>,

		/// Where the plan is written.
		#[arg(long = "Out")]
		Out:Option<String>,

		/// Read the plan back and check its schema.
		#[arg(long = "Check")]
		Check:bool,
	},

	/// Record what a tree actually contains, as a receipt.
	#[command(name = "Receipt")]
	Receipt {
		/// What was observed.
		#[arg(long = "Subject", default_value = "tree")]
		Subject:String,

		/// The variant the observation belongs to.
		#[arg(long = "Variant", default_value = "Server")]
		Variant:String,

		/// The tree to observe.
		#[arg(long = "Tree")]
		Tree:Option<String>,

		/// A services fact: observe the services instead of the files.
		#[arg(long = "Facts")]
		Facts:Option<String>,

		/// Where the receipt is written.
		#[arg(long = "Out")]
		Out:Option<String>,

		/// Read a receipt back and print what it recorded.
		#[arg(long = "Show")]
		Show:bool,
	},

	/// Compare two trees byte for byte: the replay gate.
	#[command(name = "Verify")]
	Verify {
		/// The first tree.
		#[arg(long = "A")]
		A:Option<String>,

		/// The second tree.
		#[arg(long = "B")]
		B:Option<String>,
	},

	/// Compare a plan with a receipt; the difference is the next requirement.
	#[command(name = "Reconcile")]
	Reconcile {
		/// The plan to compare.
		#[arg(long = "Plan")]
		Plan:Option<String>,

		/// The receipt to compare.
		#[arg(long = "Receipt")]
		Receipt:Option<String>,
	},

	/// Copy a tree, or move a repository between organisations.
	#[command(name = "Transfer")]
	Transfer {
		/// The tree to copy from.
		#[arg(long = "Source")]
		Source:Option<String>,

		/// The tree to copy into.
		#[arg(long = "Destination")]
		Destination:Option<String>,

		/// A repository to move between organisations (repeatable).
		#[arg(long = "Repo")]
		Repository:Vec<String>,

		/// The organisation a moved repository leaves.
		#[arg(long = "SourceOrg", default_value = "CodeEditorLand")]
		SourceOrg:String,

		/// The organisation a moved repository joins.
		#[arg(long = "DestinationOrg")]
		DestinationOrg:Option<String>,

		/// Print the plan and change nothing.
		#[arg(long = "DryRun")]
		DryRun:bool,

		/// Perform the copy or the move.
		#[arg(long = "Apply")]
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
		#[arg(long = "Store")]
		Store:Option<String>,
	},

	/// Print the review worklist: proposed candidates and unclaimed mined
	/// motifs.
	#[command(name = "Review")]
	Review {
		/// The store to read, or Target/Knowledge.redb under the Land root.
		#[arg(long = "Store")]
		Store:Option<String>,
	},

	/// Run one miner round over the assembly port (begin -> derive -> gate ->
	/// measure -> apply -> settle -> retire).
	#[command(name = "Mine")]
	Mine {
		/// Append-only ledger file for the round; omitted, no ledger is
		/// written.
		#[arg(long = "Ledger")]
		Ledger:Option<String>,

		/// Print the round without proposing candidates, recording a turn or
		/// writing the ledger.
		#[arg(long = "DryRun")]
		DryRun:bool,

		/// The store to read and write, or Target/Knowledge.redb under the
		/// Land root.
		#[arg(long = "Store")]
		Store:Option<String>,
	},

	/// Evaluate a held-out split: no session on both sides, every eval session
	/// a contiguous turn chain with recorded digests.
	#[command(name = "Eval")]
	Eval {
		/// The directory holding Train.jsonl and Eval.jsonl; defaults to
		/// Target/Sessions under the Land root.
		#[arg(long = "Out")]
		Out:Option<String>,

		/// The store to read, or Target/Knowledge.redb under the Land root.
		#[arg(long = "Store")]
		Store:Option<String>,
	},

	/// Triage every unclaimed mined motif: record an `Ignore` decision for each
	/// and claim it.
	#[command(name = "Triage")]
	Triage {
		/// Why the unclaimed motifs are not fact kinds.
		#[arg(long = "Why")]
		Why:String,

		/// The store to read and write, or Target/Knowledge.redb under the
		/// Land root.
		#[arg(long = "Store")]
		Store:Option<String>,
	},

	/// Record an `Ignore` decision for a mined motif and claim it.
	#[command(name = "Ignore")]
	Ignore {
		/// The mined motif to ignore.
		Motif:String,

		/// Why the motif is not a fact kind.
		#[arg(long = "Why")]
		Why:String,

		/// The store to read and write, or Target/Knowledge.redb under the
		/// Land root.
		#[arg(long = "Store")]
		Store:Option<String>,
	},

	/// Promote an admitted `FactKind` candidate into a `FactKind` row and claim
	/// its mined motif.
	#[command(name = "Promote")]
	Promote {
		/// The admitted candidate id.
		Id:String,

		/// The store to read and write, or Target/Knowledge.redb under the
		/// Land root.
		#[arg(long = "Store")]
		Store:Option<String>,
	},

	/// Export recorded Console sessions as redacted JSONL (one file per
	/// session).
	#[command(name = "Corpus")]
	Corpus {
		/// One session to export; omitted, every session is exported.
		#[arg(long = "Session")]
		Session:Option<String>,

		/// The directory the JSONL files are written to; defaults to
		/// Target/Sessions under the Land root.
		#[arg(long = "Out")]
		Out:Option<String>,

		/// Deterministic held-out split: sessions whose id digest modulo this
		/// number is zero go to Eval.jsonl, the rest to Train.jsonl.
		#[arg(long = "Split")]
		Split:Option<u32>,

		/// The store to read, or Target/Knowledge.redb under the Land root.
		#[arg(long = "Store")]
		Store:Option<String>,
	},

	/// Live Console over the Knowledge store: query facts, rails, machines;
	/// insert machines; advance reducers as you develop.
	#[command(name = "Console")]
	Console {
		/// The store to read, or Target/Knowledge.redb under the Land root.
		#[arg(long = "Store")]
		Store:Option<String>,

		/// Project the ConsoleViewer container's files from the CLI, then
		/// exit. Never available inside the Console itself.
		#[arg(long = "Publish")]
		Publish:bool,

		/// Build the ConsoleViewer image and start it with docker from the
		/// CLI, then exit. Never available inside the Console itself.
		#[arg(long = "Run")]
		Run:bool,
	},

	/// Build Land from a named profile, or from the configuration CLI.
	#[command(name = "Build")]
	Build {
		/// The build arguments, in the order the build parser declares them.
		#[command(flatten)]
		Argument:crate::CLI::Build::Struct,
	},

	/// Run the inference procedure (`Procedure/Infer`), or print its plan.
	#[command(name = "Infer")]
	Infer {
		/// Print the inferred plan and change nothing.
		#[arg(long = "DryRun")]
		DryRun:bool,
	},

	/// Run the substitution procedure (`Procedure/Substitute`) for one
	/// service.
	#[command(name = "Substitute")]
	Substitute {
		/// The service row key (`Id@Module`).
		#[arg(long = "Service")]
		Service:String,

		/// Print the substitution plan and change nothing.
		#[arg(long = "DryRun")]
		DryRun:bool,
	},

	/// Start the development server, or run its configuration CLI.
	#[command(name = "Run")]
	Run {
		/// The run arguments, in the order the run parser declares them.
		#[command(flatten)]
		Argument:crate::CLI::Run::Argument::Struct,
	},

	/// Inline single-use Rust `let` bindings across a tree.
	#[command(name = "Eliminate")]
	Eliminate {
		/// The eliminate arguments, in the order the parser declares them.
		#[command(flatten)]
		Argument:crate::CLI::Eliminate::Struct,
	},

	/// Run the environment-driven legacy build path.
	#[command(name = "Legacy")]
	Legacy {
		/// The external command to pass through; every word after `--`.
		#[arg(last = true)]
		Command:Vec<String>,
	},
}
