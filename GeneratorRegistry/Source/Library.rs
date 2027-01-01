//! # GeneratorRegistry: the typed generation-registry data tables
//!
//! ## Contract
//!
//! - Holds the pure generation-registry data shared by Maintain's registry,
//!   ledger view, projection, validators and gates, and by the lower
//!   `Implementation` leaf crate: the `Schema`/`Generation_Schema` tags,
//!   `Owner`, `Ledger_Finding`, `Section`, `Ledger_Row`, `Generator`,
//!   `Derivation`, `Extra_Artifact`, `Input_Kind`/`Input_Declaration` with
//!   `Declare_File`/`Declare_Owner`/`Declare_Digest`, `CLI_Kind`/`CLI_Verb`,
//!   and the committed tables `Owners()`, `Findings()`, `Overlaps()`,
//!   `Emission_Exemptions()`, `Emission_Baselines()`, `Generators()`, `Derivations()`,
//!   `Other_Artifacts()`, `Find_Derivation()` and `CLI_Verbs()`. Generator and
//!   ledger rows carry `Renderers`, `Mechanism` and `Language` metadata; typed
//!   `Emission_Exemption` and `Emission_Baseline` rows drive the generation
//!   emission gate. A `Section::Generators` derivation row carries no authored
//!   ledger copy: `Derivations()` resolves its `Ledger` projection from the
//!   single `Generators()` row with the same id, so generator ledger data is
//!   authored once.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

/// Schema tag of the rendered registry projection.
pub const Schema: &str = "Land.GeneratorRegistry/1";

/// Schema tag of the rendered generation ledger.
pub const Generation_Schema: &str = "Land.Generation/1";

/// One owner row of the generation ledger.
#[derive(Clone, Copy)]
pub struct Owner {
	/// Owner name (`Maintain`, `Exchange`, `Common`).
	pub Name: &'static str,

	/// Owner root relative to the Land root (`Element/<Name>`).
	pub Root: &'static str,

	/// Capabilities the owner provides.
	pub Provides: &'static [&'static str],
}

/// One report-mode overlap finding row of the generation ledger.
#[derive(Clone, Copy)]
pub struct Ledger_Finding {
	/// Stable finding id.
	pub ID: &'static str,

	/// The finding detail.
	pub Detail: &'static str,

	/// Finding mode; only `Report` is accepted.
	pub Mode: &'static str,

	/// The generator ids that write the overlapping trees.
	pub Writers: &'static [&'static str],
}

/// Which section of the generation ledger owns a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
	Generators,

	Artifacts,
}

/// Generation-ledger projection of one catalog derivation (`Artifacts[]` row),
/// or the projection of the single `Generators[]` row for a
/// `Section::Generators` derivation.
#[derive(Clone, Copy)]
pub struct Ledger_Row {
	pub ID: &'static str,

	pub Domain: &'static str,

	pub Producer: &'static str,

	pub Source: &'static str,

	pub Version: &'static str,

	pub Schema: &'static str,

	pub Certificate: &'static str,

	pub Certificate_Policy: &'static str,

	pub Inputs: &'static [&'static str],

	pub Outputs: &'static [&'static str],

	pub Regen: &'static str,

	pub Policy: &'static str,

	pub Gate: &'static str,

	/// Every renderer or helper source file this row owns.
	pub Renderers: &'static [&'static str],

	/// Canonical emission mechanism of this row.
	pub Mechanism: Mechanism,

	/// Emitted source language of this row.
	pub Language: Language,
}

/// Placeholder ledger projection for `Section::Generators` derivation rows;
/// `Derivations()` replaces it with the projection of the authored
/// `Generators()` row.
const Empty_Ledger: Ledger_Row = Ledger_Row {
	ID: "",

	Domain: "",

	Producer: "",

	Source: "",

	Version: "",

	Schema: "",

	Certificate: "",

	Certificate_Policy: "",

	Inputs: &[],

	Outputs: &[],

	Regen: "",

	Policy: "",

	Gate: "",

	Renderers: &[],

	Mechanism: Mechanism::Config,

	Language: Language::Other,
};

/// One generator row in the generation ledger (`Generators[]`).
#[derive(Clone, Copy)]
pub struct Generator {
	pub ID: &'static str,

	pub Owner: &'static str,

	pub Producer: &'static str,

	pub Source: &'static str,

	pub Version: &'static str,

	pub Schema: &'static str,

	pub Certificate: &'static str,

	pub Certificate_Policy: &'static str,

	pub Regen: &'static str,

	pub Policy: &'static str,

	pub Status: &'static str,

	pub Model: &'static str,

	pub Inputs: &'static [&'static str],

	pub Outputs: &'static [&'static str],

	pub Renderer: &'static str,

	pub Effect: &'static str,

	pub Gate: &'static str,

	/// Codegen verb spelling when this generator is a `Codegen` operation;
	/// empty otherwise. This is the single authored verb/ledger link:
	/// `Maintain::Registry::Ledger_ID` derives the `Codegen_Verb` ledger id
	/// from it.
	pub Verb: &'static str,

	/// Every renderer or helper source file this generator owns.
	pub Renderers: &'static [&'static str],

	/// Canonical emission mechanism of this generator.
	pub Mechanism: Mechanism,

	/// Emitted source language of this generator.
	pub Language: Language,
}

/// One catalog derivation domain and its ledger projection.
#[derive(Clone, Copy)]
pub struct Derivation {
	/// Stable domain id (`Hosted::Derivation::Domain::ID`).
	pub ID: &'static str,

	/// Domain version (`Hosted::Derivation::Domain::VERSION`).
	pub Version: &'static str,

	pub Description: &'static str,

	/// Top-level CLI verb that regenerates or checks this domain.
	pub Verb: &'static str,

	/// Ledger section that owns `Ledger.ID`.
	pub Section: Section,

	/// 1-based order in the committed `Artifacts[]` array; `None` when the row
	/// lives in `Generators[]`.
	pub Artifact_Order: Option<u8>,

	/// Ledger projection of this domain. Artifact rows author it here;
	/// `Section::Generators` rows author `Empty_Ledger` and `Derivations()`
	/// resolves the projection from the single `Generators()` row.
	pub Ledger: Ledger_Row,
}

/// One declared artifact family that is not a catalog derivation.
#[derive(Clone, Copy)]
pub struct Extra_Artifact {
	pub Order: u8,

	pub Ledger: Ledger_Row,
}

/// One emission mechanism of a generation-ledger row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mechanism {
	/// Rust tokens built by `quote!` and printed by `Hosted::Code::Pretty`.
	Quote,

	/// TypeScript AST built by `Syntactic::TypeScript` and rendered by its machine.
	Syntactic,

	/// Compile-time macro or proc-macro expansion.
	Macro,

	/// Template text explicitly exempt from AST emission checks.
	TemplateExempt,

	/// Human-readable report or certificate text.
	Report,

	/// Configuration or wire data.
	Config,
}

impl Mechanism {
	/// The wire spelling of this mechanism.
	pub fn Label(&self) -> &'static str {
		match self {
			Self::Quote => "Quote",

			Self::Syntactic => "Syntactic",

			Self::Macro => "Macro",

			Self::TemplateExempt => "TemplateExempt",

			Self::Report => "Report",

			Self::Config => "Config",
		}
	}

	/// Parses the wire spelling of a mechanism.
	pub fn From_Label(Text: &str) -> Option<Self> {
		match Text {
			"Quote" => Some(Self::Quote),

			"Syntactic" => Some(Self::Syntactic),

			"Macro" => Some(Self::Macro),

			"TemplateExempt" => Some(Self::TemplateExempt),

			"Report" => Some(Self::Report),

			"Config" => Some(Self::Config),

			_ => None,
		}
	}
}

/// One emitted source language of a generation-ledger row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
	Rust,

	TypeScript,

	Proto,

	Other,
}

impl Language {
	/// The wire spelling of this language.
	pub fn Label(&self) -> &'static str {
		match self {
			Self::Rust => "Rust",

			Self::TypeScript => "TypeScript",

			Self::Proto => "Proto",

			Self::Other => "Other",
		}
	}

	/// Parses the wire spelling of a language.
	pub fn From_Label(Text: &str) -> Option<Self> {
		match Text {
			"Rust" => Some(Self::Rust),

			"TypeScript" => Some(Self::TypeScript),

			"Proto" => Some(Self::Proto),

			"Other" => Some(Self::Other),

			_ => None,
		}
	}
}

/// One manual emission pattern checked by the generation emission gate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Emission_Pattern {
	Fmt,

	PushStr,

	Replace,

	Find,

	Write,

	Template,
}

impl Emission_Pattern {
	/// The wire spelling of this pattern.
	pub fn Label(&self) -> &'static str {
		match self {
			Self::Fmt => "Fmt",

			Self::PushStr => "PushStr",

			Self::Replace => "Replace",

			Self::Find => "Find",

			Self::Write => "Write",

			Self::Template => "Template",
		}
	}

	/// Parses the wire spelling of a pattern.
	pub fn From_Label(Text: &str) -> Option<Self> {
		match Text {
			"Fmt" => Some(Self::Fmt),

			"PushStr" => Some(Self::PushStr),

			"Replace" => Some(Self::Replace),

			"Find" => Some(Self::Find),

			"Write" => Some(Self::Write),

			"Template" => Some(Self::Template),

			_ => None,
		}
	}
}

/// Why one emission pattern occurrence is exempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Emission_Kind {
	RefusalText,

	Path,

	RowLookup,

	Report,

	Config,

	Doc,

	Test,

	ShellTemplate,

	PrinterInternals,
}

impl Emission_Kind {
	/// The wire spelling of this exemption kind.
	pub fn Label(&self) -> &'static str {
		match self {
			Self::RefusalText => "RefusalText",

			Self::Path => "Path",

			Self::RowLookup => "RowLookup",

			Self::Report => "Report",

			Self::Config => "Config",

			Self::Doc => "Doc",

			Self::Test => "Test",

			Self::ShellTemplate => "ShellTemplate",

			Self::PrinterInternals => "PrinterInternals",
		}
	}

	/// Parses the wire spelling of an exemption kind.
	pub fn From_Label(Text: &str) -> Option<Self> {
		match Text {
			"RefusalText" => Some(Self::RefusalText),

			"Path" => Some(Self::Path),

			"RowLookup" => Some(Self::RowLookup),

			"Report" => Some(Self::Report),

			"Config" => Some(Self::Config),

			"Doc" => Some(Self::Doc),

			"Test" => Some(Self::Test),

			"ShellTemplate" => Some(Self::ShellTemplate),

			"PrinterInternals" => Some(Self::PrinterInternals),

			_ => None,
		}
	}
}

/// One typed exemption of a non-source emission pattern occurrence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Emission_Exemption {
	/// Registered generator, artifact or renderer source path.
	pub Source: &'static str,

	/// The emission pattern the exemption covers.
	pub Pattern: Emission_Pattern,

	/// Why the occurrence is legitimate.
	pub Kind: Emission_Kind,

	/// Human-readable reason tied to the occurrence kind.
	pub Reason: &'static str,

	/// Owning owner name.
	pub Owner: &'static str,

	/// Sharing task that owns the exemption until it is removed.
	pub Task: &'static str,
}

/// One committed per-source/per-pattern manual-emission baseline count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Emission_Baseline {
	/// Registered generator, artifact or renderer source path.
	pub Source: &'static str,

	/// Pattern whose manual-emission sites are baselined.
	pub Pattern: Emission_Pattern,

	/// Exact current count of flagged sites for this source and pattern.
	pub Count: usize,
}

/// How one declared validator or gate input is matched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input_Kind {
	/// A root-relative file, directory or glob.
	File,

	/// A `GeneratorRegistry::Owners` name whose tree or generated outputs are
	/// read.
	Owner,

	/// A generation-ledger input or output selector (`path` or `path#Section`).
	Digest,
}

impl Input_Kind {
	/// The wire spelling of this input kind.
	pub fn Label(&self) -> &'static str {
		match self {
			Self::File => "file",

			Self::Owner => "owner",

			Self::Digest => "digest",
		}
	}
}

/// One explicit validator or gate input declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Input_Declaration {
	/// Whether the value names a file, an owner or a digest selector.
	pub Kind: Input_Kind,

	/// File path/directory/glob, owner name or ledger selector.
	pub Value: &'static str,
}

/// Declare one file, directory or glob input.
pub const fn Declare_File(Value: &'static str) -> Input_Declaration {
	Input_Declaration { Kind: Input_Kind::File, Value }
}

/// Declare one owner input (`GeneratorRegistry::Owners` name).
pub const fn Declare_Owner(Value: &'static str) -> Input_Declaration {
	Input_Declaration { Kind: Input_Kind::Owner, Value }
}

/// Declare one generation-ledger selector input (`path` or `path#Section`).
pub const fn Declare_Digest(Value: &'static str) -> Input_Declaration {
	Input_Declaration { Kind: Input_Kind::Digest, Value }
}

/// Which CLI surface exposes a registry verb.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CLI_Kind {
	Codegen,

	Derivations,

	Domain,
}

/// One registry-backed CLI verb.
#[derive(Clone, Copy)]
pub struct CLI_Verb {
	pub Name: &'static str,

	pub Description: &'static str,

	pub Kind: CLI_Kind,
}

/// Every owner row in committed generation-ledger order.
pub fn Owners() -> &'static [Owner] {
	static ROWS: &[Owner] = &[
		Owner {
			Name: "Maintain",

			Root: "Element/Maintain",

			Provides: &["Codegen", "MountainComposition"],
		},
		Owner {
			Name: "Exchange",

			Root: "Element/Exchange",

			Provides: &["Catalog"],
		},
		Owner { Name: "Common", Root: "Element/Common", Provides: &["DTO"] },
	];

	ROWS
}

/// Every report-mode overlap finding in committed generation-ledger order.
pub fn Findings() -> &'static [Ledger_Finding] {

	static ROWS: &[Ledger_Finding] = &[];

	ROWS
}

/// Output paths whose duplicate producer is allowlisted in report mode.
///
/// `Build::Order::Build_From` also consults this table: an allowlisted path
/// written by two producers is a duplicate-producer read-modify-write pair, so
/// neither producer's read of that path creates a producer ordering edge.
/// Empty: every generated output has one producer, and a duplicate-producer
/// read-modify-write on a Rest fact input such as
/// `Element/Mountain/tauri.conf.json` is refused so a build cannot churn the
/// input digest the fact snapshot records.
pub fn Overlaps() -> &'static [&'static str] { &[] }

/// Typed exemptions of non-source emission pattern occurrences. Every entry
/// names a registered ledger source and must match at least one occurrence in
/// that source; exempt sources are still scanned and counted.
pub fn Emission_Exemptions() -> &'static [Emission_Exemption] {

	static ROWS: &[Emission_Exemption] = &[
		Emission_Exemption {
			Source: "Element/Maintain/CodegenReverse/Source/Reverse/Fn.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal and validation message text only.",

			Owner: "Maintain",

			Task: "task-115",
		},

		Emission_Exemption {
			Source: "Element/Mountain/Composition/Configuration/Source/Fact/Commands/Fn.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text only.",

			Owner: "Mountain",

			Task: "task-115",
		},

		Emission_Exemption {
			Source: "Element/Maintain/CodegenDTO/Source/Generator/DTO/Fn.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text only.",

			Owner: "Maintain",

			Task: "task-115",
		},

		Emission_Exemption {
			Source: "Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocol.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Validation and refusal message text.",

			Owner: "Maintain",

			Task: "task-115",
		},

		Emission_Exemption {
			Source: "Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocol.rs",

			Pattern: Emission_Pattern::Find,

			Kind: Emission_Kind::RowLookup,

			Reason: "Row-field lookup over derived protocol rows.",

			Owner: "Maintain",

			Task: "task-115",
		},

		Emission_Exemption {
			Source: "Element/Maintain/CodegenProtocol/Source/Protocol/Fn.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text only.",

			Owner: "Maintain",

			Task: "task-115",
		},

		Emission_Exemption {
			Source: "Element/Maintain/CodegenLanguageFeatureSurface/Source/LanguageFeatureSurface/Fn.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text only.",

			Owner: "Maintain",

			Task: "task-115",
		},

		Emission_Exemption {
			Source: "Element/Maintain/CodegenEndpoint/Source/Endpoint.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text.",

			Owner: "Maintain",

			Task: "task-115",
		},

		Emission_Exemption {
			Source: "Element/Maintain/CodegenEndpoint/Source/Endpoint.rs",

			Pattern: Emission_Pattern::Find,

			Kind: Emission_Kind::RowLookup,

			Reason: "Row-field lookup in generated endpoint data.",

			Owner: "Maintain",

			Task: "task-115",
		},

		Emission_Exemption {
			Source: "Element/Maintain/CodegenSkyBridgeAdapters/Source/SkyBridgeAdapters.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text.",

			Owner: "Maintain",

			Task: "task-115",
		},

		Emission_Exemption {
			Source: "Element/Maintain/CodegenSkyBridgeAdapters/Source/SkyBridgeAdapters.rs",

			Pattern: Emission_Pattern::Find,

			Kind: Emission_Kind::RowLookup,

			Reason: "Row-field lookup over bridge rows.",

			Owner: "Maintain",

			Task: "task-115",
		},

		Emission_Exemption {
			Source: "Element/Maintain/CodegenEnvironmentRegistry/Source/EnvironmentRegistry.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text; projection bytes live in Hosted::Environment::Render.",

			Owner: "Maintain",

			Task: "task-115",
		},

		Emission_Exemption {
			Source: "Element/Maintain/CodegenURISchemeRegistry/Source/URISchemeRegistry.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text.",

			Owner: "Maintain",

			Task: "task-115",
		},

		Emission_Exemption {
			Source: "Element/Maintain/CodegenURISchemeRegistry/Source/URISchemeRegistry.rs",

			Pattern: Emission_Pattern::Find,

			Kind: Emission_Kind::RowLookup,

			Reason: "Row-field lookup in generated URI scheme data.",

			Owner: "Maintain",

			Task: "task-115",
		},

		Emission_Exemption {
			Source: "Element/Maintain/CodegenTerminalRegistry/Source/TerminalRegistry.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text.",

			Owner: "Maintain",

			Task: "task-115",
		},

		Emission_Exemption {
			Source: "Element/Maintain/CodegenTerminalRegistry/Source/TerminalRegistry.rs",

			Pattern: Emission_Pattern::Find,

			Kind: Emission_Kind::RowLookup,

			Reason: "Row-field lookup in generated terminal data.",

			Owner: "Maintain",

			Task: "task-115",
		},

		Emission_Exemption {
			Source: "Element/Maintain/CodegenValueConverters/Source/ValueConverters.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text.",

			Owner: "Maintain",

			Task: "task-115",
		},

		Emission_Exemption {
			Source: "Element/Maintain/CodegenValueConverters/Source/ValueConverters.rs",

			Pattern: Emission_Pattern::Find,

			Kind: Emission_Kind::RowLookup,

			Reason: "Row-field lookup over converter rows.",

			Owner: "Maintain",

			Task: "task-115",
		},

		Emission_Exemption {
			Source: "Element/Maintain/CodegenObjectOwnership/Source/ObjectOwnership.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text only.",

			Owner: "Maintain",

			Task: "task-115",
		},

		Emission_Exemption {
			Source: "Element/Maintain/CodegenPathLayout/Source/PathLayout.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text only.",

			Owner: "Maintain",

			Task: "task-115",
		},

		Emission_Exemption {
			Source: "Element/Maintain/CodegenRoute/Source/Route.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text only.",

			Owner: "Maintain",

			Task: "task-115",
		},

		Emission_Exemption {
			Source: "Element/Maintain/CodegenWindBridge/Source/WindBridge.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text only.",

			Owner: "Maintain",

			Task: "task-115",
		},

		Emission_Exemption {
			Source: "Element/Maintain/CodegenFramework/Source/Framework.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text only.",

			Owner: "Maintain",

			Task: "task-115",
		},

		Emission_Exemption {
			Source: "Element/Maintain/CodegenIdentity/Source/Identity/BuildInfo/Emit.rs",

			Pattern: Emission_Pattern::Find,

			Kind: Emission_Kind::Config,

			Reason: "tauri.conf.json version splice scans an authored JSON config document, not generated source.",

			Owner: "Maintain",

			Task: "task-152",
		},

		Emission_Exemption {
			Source: "Element/Maintain/CodegenFramework/Source/AlembicRegister.rs",

			Pattern: Emission_Pattern::Replace,

			Kind: Emission_Kind::Doc,

			Reason: "Markdown table cell escaping in the generated Alembic Register document (non-source report text).",

			Owner: "Maintain",

			Task: "task-152",
		},

		Emission_Exemption {
			Source: "Element/Maintain/Configuration/Source/Derivation/GroveAPIBridge.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal messages and generated projection labels only.",

			Owner: "Maintain",

			Task: "task-119",
		},

		Emission_Exemption {
			Source: "Element/Maintain/Configuration/Source/Derivation/GroveAPIBridge/Policy.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text only.",

			Owner: "Maintain",

			Task: "task-119",
		},
	];

	ROWS
}

/// Committed per-source/per-pattern manual-emission baseline counts. The
/// emission gate fails on a new source, a new pattern, an increased count or
/// a stale count; burn the rows down to empty as emitters convert.
pub fn Emission_Baselines() -> &'static [Emission_Baseline] {

	static ROWS: &[Emission_Baseline] = &[
		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Communication/Telemetry/Schema.rs",

			Pattern: Emission_Pattern::Find,

			Count: 3,
		},

		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Communication/Telemetry/Schema.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 32,
		},

		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Communication/Telemetry/Schema.rs",

			Pattern: Emission_Pattern::Write,

			Count: 13,
		},

		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Communication/Transport/Policy.rs",

			Pattern: Emission_Pattern::Find,

			Count: 1,
		},

		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Communication/Transport/Policy.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 97,
		},

		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Communication/Transport/Policy.rs",

			Pattern: Emission_Pattern::Replace,

			Count: 3,
		},

		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Communication/Transport/Policy.rs",

			Pattern: Emission_Pattern::Write,

			Count: 1,
		},

		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Domain/EnvironmentDescriptor/Project.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 22,
		},

		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Domain/EnvironmentDescriptor/Project.rs",

			Pattern: Emission_Pattern::Replace,

			Count: 3,
		},

		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Domain/EnvironmentDescriptor/Project.rs",

			Pattern: Emission_Pattern::Write,

			Count: 7,
		},

		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Domain/Route/Project.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 17,
		},

		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Domain/Route/Project.rs",

			Pattern: Emission_Pattern::Write,

			Count: 3,
		},

		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Domain/RouteShell/Project.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 8,
		},

		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/ObjectOwnership/Render.rs",

			Pattern: Emission_Pattern::Find,

			Count: 1,
		},

		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/ObjectOwnership/Render.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 2,
		},

		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/ObjectOwnership/Render.rs",

			Pattern: Emission_Pattern::Template,

			Count: 2,
		},

		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/ObjectOwnership/Render.rs",

			Pattern: Emission_Pattern::Write,

			Count: 2,
		},

		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Provider/Registration.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 25,
		},

		Emission_Baseline {
			Source: "Element/Common/Configuration/Source/Provider/Registration.rs",

			Pattern: Emission_Pattern::Write,

			Count: 5,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenContract/Source/Contract/Render.rs",

			Pattern: Emission_Pattern::Fmt,

			Count: 10,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenContract/Source/Contract/Render.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 2,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenContract/Source/Contract/Render.rs",

			Pattern: Emission_Pattern::Template,

			Count: 5,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenEndpoint/Source/Endpoint.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 6,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenEndpoint/Source/Endpoint.rs",

			Pattern: Emission_Pattern::Template,

			Count: 1,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenEndpoint/Source/Endpoint.rs",

			Pattern: Emission_Pattern::Write,

			Count: 7,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenIdentity/Source/Identity/Vocabulary/Render.rs",

			Pattern: Emission_Pattern::Find,

			Count: 1,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenIdentity/Source/Identity/Vocabulary/Render.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 13,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenIdentity/Source/Identity/Vocabulary/Render.rs",

			Pattern: Emission_Pattern::Write,

			Count: 3,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocol.rs",

			Pattern: Emission_Pattern::Fmt,

			Count: 9,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenObjectOwnership/Source/ObjectOwnership/Families.rs",

			Pattern: Emission_Pattern::Find,

			Count: 1,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenProtocol/Source/Protocol/Render.rs",

			Pattern: Emission_Pattern::Find,

			Count: 2,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenReverse/Source/Reverse/Render.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 3,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenReverse/Source/Reverse/Render.rs",

			Pattern: Emission_Pattern::Replace,

			Count: 1,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenReverse/Source/Reverse/Render.rs",

			Pattern: Emission_Pattern::Write,

			Count: 1,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenReverse/Source/Reverse/RenderAdapters.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 5,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenReverse/Source/Reverse/RenderProtocol.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 4,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenServices/Source/Services/Registry/RenderTypeScript.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 8,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenSkyBridgeAdapters/Source/SkyBridgeAdapters.rs",

			Pattern: Emission_Pattern::Fmt,

			Count: 3,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenSkyBridgeAdapters/Source/SkyBridgeAdapters.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 14,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenSkyBridgeAdapters/Source/SkyBridgeAdapters.rs",

			Pattern: Emission_Pattern::Replace,

			Count: 1,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenSkyBridgeAdapters/Source/SkyBridgeAdapters.rs",

			Pattern: Emission_Pattern::Write,

			Count: 13,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenSync/Source/Sync/Registry/Channel/Render.rs",

			Pattern: Emission_Pattern::Find,

			Count: 1,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenTerminalRegistry/Source/TerminalRegistry.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 9,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenTerminalRegistry/Source/TerminalRegistry.rs",

			Pattern: Emission_Pattern::Template,

			Count: 2,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenTerminalRegistry/Source/TerminalRegistry.rs",

			Pattern: Emission_Pattern::Write,

			Count: 13,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenURISchemeRegistry/Source/URISchemeRegistry.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 11,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenURISchemeRegistry/Source/URISchemeRegistry.rs",

			Pattern: Emission_Pattern::Template,

			Count: 2,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenURISchemeRegistry/Source/URISchemeRegistry.rs",

			Pattern: Emission_Pattern::Write,

			Count: 4,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenValueConverters/Source/ValueConverters.rs",

			Pattern: Emission_Pattern::Fmt,

			Count: 12,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenValueConverters/Source/ValueConverters.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 6,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenValueConverters/Source/ValueConverters.rs",

			Pattern: Emission_Pattern::Replace,

			Count: 1,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenValueConverters/Source/ValueConverters.rs",

			Pattern: Emission_Pattern::Template,

			Count: 2,
		},

		Emission_Baseline {
			Source: "Element/Maintain/CodegenValueConverters/Source/ValueConverters.rs",

			Pattern: Emission_Pattern::Write,

			Count: 10,
		},

		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/CommandWire/Render.rs",

			Pattern: Emission_Pattern::Find,

			Count: 1,
		},

		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/Derivation/Functionality/Projection.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 5,
		},

		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/Derivation/Functionality/Projection.rs",

			Pattern: Emission_Pattern::Template,

			Count: 1,
		},

		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/Derivation/Functionality/Projection.rs",

			Pattern: Emission_Pattern::Write,

			Count: 2,
		},

		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/FeatureCore/ProfileSurfaces.rs",

			Pattern: Emission_Pattern::Find,

			Count: 3,
		},

		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/FeatureCore/ProfileSurfaces.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 6,
		},

		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/FeatureCore/ProfileSurfaces.rs",

			Pattern: Emission_Pattern::Write,

			Count: 3,
		},

		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/FeatureCore/Render.rs",

			Pattern: Emission_Pattern::Find,

			Count: 3,
		},

		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/FeatureCore/Render.rs",

			Pattern: Emission_Pattern::Fmt,

			Count: 6,
		},

		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/FeatureCore/Render.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 49,
		},

		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/FeatureCore/Render.rs",

			Pattern: Emission_Pattern::Template,

			Count: 1,
		},

		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/FeatureCore/Render.rs",

			Pattern: Emission_Pattern::Write,

			Count: 9,
		},

		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/FeatureCore/ServicePlan.rs",

			Pattern: Emission_Pattern::Find,

			Count: 2,
		},

		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/FeatureCore/ServicePlan.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 6,
		},

		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/FeatureCore/ServicePlan.rs",

			Pattern: Emission_Pattern::Template,

			Count: 2,
		},

		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/FeatureCore/ServicePlan.rs",

			Pattern: Emission_Pattern::Write,

			Count: 5,
		},

		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/Tools/Derive.rs",

			Pattern: Emission_Pattern::Find,

			Count: 1,
		},

		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/Tools/TauriSurface.rs",

			Pattern: Emission_Pattern::Find,

			Count: 6,
		},

		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/Tools/TauriSurface.rs",

			Pattern: Emission_Pattern::Fmt,

			Count: 2,
		},

		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/Tools/TauriSurface.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 8,
		},

		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/Tools/TauriSurface.rs",

			Pattern: Emission_Pattern::Replace,

			Count: 1,
		},

		Emission_Baseline {
			Source: "Element/Maintain/DecisionPolicy/Source/Render.rs",

			Pattern: Emission_Pattern::Find,

			Count: 2,
		},

		Emission_Baseline {
			Source: "Element/Maintain/DecisionPolicy/Source/Render.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 17,
		},

		Emission_Baseline {
			Source: "Element/Maintain/DecisionPolicy/Source/Render.rs",

			Pattern: Emission_Pattern::Write,

			Count: 5,
		},

		Emission_Baseline {
			Source: "Element/Maintain/DeriveFactKeys/Source/FactKeys/Render.rs",

			Pattern: Emission_Pattern::Replace,

			Count: 2,
		},

		Emission_Baseline {
			Source: "Element/Maintain/DeriveTransport/Source/Transport/Project/Process.rs",

			Pattern: Emission_Pattern::Find,

			Count: 2,
		},

		Emission_Baseline {
			Source: "Element/Maintain/DeriveTransport/Source/Transport/Project/Process.rs",

			Pattern: Emission_Pattern::Fmt,

			Count: 2,
		},

		Emission_Baseline {
			Source: "Element/Maintain/DeriveTransport/Source/Transport/Project/Process.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 9,
		},

		Emission_Baseline {
			Source: "Element/Maintain/DeriveTransport/Source/Transport/Project/Process.rs",

			Pattern: Emission_Pattern::Template,

			Count: 2,
		},

		Emission_Baseline {
			Source: "Element/Maintain/DeriveTransport/Source/Transport/Project/SurfaceDescriptor.rs",

			Pattern: Emission_Pattern::Find,

			Count: 6,
		},

		Emission_Baseline {
			Source: "Element/Maintain/DeriveTransport/Source/Transport/Project/SurfaceDescriptor.rs",

			Pattern: Emission_Pattern::Fmt,

			Count: 2,
		},

		Emission_Baseline {
			Source: "Element/Maintain/DeriveTransport/Source/Transport/Project/SurfaceDescriptor.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 20,
		},

		Emission_Baseline {
			Source: "Element/Maintain/DeriveTransport/Source/Transport/Project/SurfaceGraph.rs",

			Pattern: Emission_Pattern::Find,

			Count: 2,
		},

		Emission_Baseline {
			Source: "Element/Maintain/DeriveTransport/Source/Transport/Project/SurfaceGraph.rs",

			Pattern: Emission_Pattern::Fmt,

			Count: 3,
		},

		Emission_Baseline {
			Source: "Element/Maintain/DeriveTransport/Source/Transport/Project/SurfaceGraph.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 22,
		},

		Emission_Baseline {
			Source: "Element/Maintain/DeriveTransport/Source/Transport/Project/TypeShape.rs",

			Pattern: Emission_Pattern::Find,

			Count: 3,
		},

		Emission_Baseline {
			Source: "Element/Maintain/DeriveTransport/Source/Transport/Project/TypeShape.rs",

			Pattern: Emission_Pattern::Fmt,

			Count: 1,
		},

		Emission_Baseline {
			Source: "Element/Maintain/DeriveTransport/Source/Transport/Project/TypeShape.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 8,
		},

		Emission_Baseline {
			Source: "Element/Maintain/Implementation/Source/Implementation/Derive/Fn.rs",

			Pattern: Emission_Pattern::Find,

			Count: 3,
		},

		Emission_Baseline {
			Source: "Element/Maintain/StateAuthority/Source/Library.rs",

			Pattern: Emission_Pattern::Find,

			Count: 16,
		},

		Emission_Baseline {
			Source: "Element/Maintain/StateAuthority/Source/Library.rs",

			Pattern: Emission_Pattern::Fmt,

			Count: 1,
		},

		Emission_Baseline {
			Source: "Element/Maintain/StateAuthority/Source/Library.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 2,
		},

		Emission_Baseline {
			Source: "Element/Maintain/ToolsCore/Source/NLS/Projection.rs",

			Pattern: Emission_Pattern::Find,

			Count: 6,
		},

		Emission_Baseline {
			Source: "Element/Maintain/ToolsCore/Source/NLS/Projection.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 40,
		},

		Emission_Baseline {
			Source: "Element/Maintain/ToolsCore/Source/NLS/Projection.rs",

			Pattern: Emission_Pattern::Write,

			Count: 28,
		},

		Emission_Baseline {
			Source: "Element/Rest/Configuration/Source/Bundle/Manifest/Schema.rs",

			Pattern: Emission_Pattern::Fmt,

			Count: 4,
		},

		Emission_Baseline {
			Source: "Element/Rest/Configuration/Source/Bundle/Manifest/Schema.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 6,
		},

		Emission_Baseline {
			Source: "Element/Rest/Configuration/Source/Bundle/Manifest/Schema.rs",

			Pattern: Emission_Pattern::Replace,

			Count: 1,
		},

		Emission_Baseline {
			Source: "Element/Rest/Configuration/Source/Fact/Upstream/Contribution/ConfigurationModel.rs",

			Pattern: Emission_Pattern::Find,

			Count: 7,
		},

		Emission_Baseline {
			Source: "Element/Rest/Configuration/Source/Fact/Upstream/Contribution/ConfigurationModel.rs",

			Pattern: Emission_Pattern::Replace,

			Count: 2,
		},

		Emission_Baseline {
			Source: "Element/Rest/Configuration/Source/Fact/Upstream/Contribution/ConfigurationModel.rs",

			Pattern: Emission_Pattern::Write,

			Count: 22,
		},

		Emission_Baseline {
			Source: "Element/Rest/Configuration/Source/Fact/Upstream/Contribution/Projection.rs",

			Pattern: Emission_Pattern::Find,

			Count: 4,
		},

		Emission_Baseline {
			Source: "Element/Rest/Configuration/Source/Fact/Upstream/Contribution/Projection.rs",

			Pattern: Emission_Pattern::Replace,

			Count: 4,
		},

		Emission_Baseline {
			Source: "Element/Rest/Configuration/Source/Fact/Upstream/Contribution/Projection.rs",

			Pattern: Emission_Pattern::Write,

			Count: 26,
		},

		Emission_Baseline {
			Source: "Element/Rest/Configuration/Source/Fact/Upstream/VSCodeSchema/Write.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 5,
		},

		Emission_Baseline {
			Source: "Element/Rest/Configuration/Source/Fact/Upstream/VSCodeSchema/Write.rs",

			Pattern: Emission_Pattern::Write,

			Count: 3,
		},

		Emission_Baseline {
			Source: "Substrate/Hosted/Source/Diagnostic/CodeRegistry.rs",

			Pattern: Emission_Pattern::Find,

			Count: 1,
		},

		Emission_Baseline {
			Source: "Substrate/Hosted/Source/Diagnostic/CodeRegistry.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 19,
		},

		Emission_Baseline {
			Source: "Substrate/Hosted/Source/Diagnostic/CodeRegistry.rs",

			Pattern: Emission_Pattern::Template,

			Count: 2,
		},

		Emission_Baseline {
			Source: "Substrate/Hosted/Source/Diagnostic/MessageCatalog.rs",

			Pattern: Emission_Pattern::Find,

			Count: 3,
		},

		Emission_Baseline {
			Source: "Substrate/Hosted/Source/Diagnostic/MessageCatalog.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 4,
		},

		Emission_Baseline {
			Source: "Substrate/Hosted/Source/Environment/Render.rs",

			Pattern: Emission_Pattern::Fmt,

			Count: 11,
		},

		Emission_Baseline {
			Source: "Substrate/Hosted/Source/Environment/Render.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 3,
		},

		Emission_Baseline {
			Source: "Substrate/Hosted/Source/Environment/Render.rs",

			Pattern: Emission_Pattern::Template,

			Count: 17,
		},

		Emission_Baseline {
			Source: "Substrate/Hosted/Source/ErrorTaxonomy.rs",

			Pattern: Emission_Pattern::Find,

			Count: 11,
		},

		Emission_Baseline {
			Source: "Substrate/Hosted/Source/ErrorTaxonomy.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 29,
		},

		Emission_Baseline {
			Source: "Substrate/Hosted/Source/ErrorTaxonomy.rs",

			Pattern: Emission_Pattern::Replace,

			Count: 1,
		},

		Emission_Baseline {
			Source: "Substrate/Identity/Source/BuildInfo/Render/Rust.rs",

			Pattern: Emission_Pattern::Fmt,

			Count: 1,
		},

		Emission_Baseline {
			Source: "Substrate/Identity/Source/BuildInfo/Render/Rust.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 5,
		},

		Emission_Baseline {
			Source: "Substrate/Identity/Source/BuildInfo/Render/TypeScript.rs",

			Pattern: Emission_Pattern::PushStr,

			Count: 4,
		},

		Emission_Baseline {
			Source: "Element/Maintain/Configuration/Source/Derivation/GroveAPIBridge.rs",

			Pattern: Emission_Pattern::Template,

			Count: 1,
		},
	];

	ROWS
}

/// Every `Generators[]` row in committed ledger order.
pub fn Generators() -> &'static [Generator] {

	static ROWS: &[Generator] = &[
		Generator {
			ID: "Maintain.Codegen.Product",

			Owner: "Maintain",

			Producer: "Maintain Codegen Product",

			Source: "Element/Maintain/CodegenProduct/Source/Product.rs",

			Version: "1.0.0",

			Schema: "Land.Product/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen Product",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",

			Model: "Product::Document at Element/Sky/Public/product.json plus the resolved Product* environment overlay",

			Inputs: &[
				"Element/Sky/Public/product.json",

				".env.Land",

				".env.Land.Production",

				".env.Land.Node",

				".env.Land.Extensions",

				".env.Land.Telemetry",

				".env.Land.Diagnostics",

				".env.Land.Bundled",

				".env.Land.Shim",

				".env.Land.Production.Node",

				".env.Land.Production.Extensions",

				".env.Land.Production.Telemetry",

				".env.Land.Production.Diagnostics",

				".env.Land.Production.Bundled",

				".env.Land.Production.Shim",

				"Product* environment variables",

				"Dependency/Microsoft/Dependency/Editor/extensions/*/package.json",

				"Dependency/Microsoft/Dependency/Editor/product.json",

				"Element/Rest/Target/Microsoft/VSCode/extensions/*/package.json",

				"Element/Rest/Configuration/Source/Exclude/Family.rs",

				"Element/Common/Configuration/Source/Runtime/Environment/Keys/Caller.rs",

				"Element/Rest/Configuration/Source/Bundle/Manifest/Schema.rs",

				"Element/Rest/Configuration/Source/Bundle/Manifest/Model/Manifest.rs",

				"Element/Rest/Configuration/Source/Bundle/Manifest/Model/Runtime.rs",

				"Element/Rest/Configuration/Source/Bundle/Manifest/Constants/Manifest_Schema.rs",

				"Element/Common/Configuration/Source/Bundle/Manifest/Model/File.rs",
			],

			Outputs: &[
				"Element/Sky/Public/product.json",

				"Element/Common/TypeScript/Generated/RestBundle.ts",
			],

			Renderer: "JSON",

			Effect: "Merge the resolved Product* variables into product.json when the bytes differ and render the Rest bundle manifest typed TypeScript projection from the Rest bundle owner schema",

			Gate: "CodegenCheck",

			Verb: "Product",

			Renderers: &[
				"Element/Maintain/CodegenProduct/Source/Product.rs",

				"Element/Rest/Configuration/Source/Bundle/Manifest/Schema.rs",
			],

			Mechanism: Mechanism::Syntactic,

			Language: Language::TypeScript,
		},

		Generator {
			ID: "Maintain.Codegen.Identity",

			Owner: "Maintain",

			Producer: "Maintain Codegen Identity",

			Source: "Element/Maintain/CodegenIdentity/Source/Identity/Fn.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.Identity/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen Identity",

			Policy: "Mixed",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",

			Model: "CodegenIdentity::Identity::Struct projected from product.json plus the folded LanguageID/Vocabulary enums, derived-store identifier rows, the BuildInfo product/version/channel/commit projections and the extensionsGallery constants Common::Probe::Gallery reads",

			Inputs: &[
				"Element/Sky/Public/product.json",

				"Element/Maintain/CodegenIdentity/Source/ProductIdentity.ts",

				"Element/Common/Configuration/Source/Runtime/Environment/Keys/Caller.rs",

				".env.Land",

				".env.Land.Production",

				".env.Land.Node",

				".env.Land.Extensions",

				".env.Land.Telemetry",

				".env.Land.Diagnostics",

				".env.Land.Bundled",

				".env.Land.Shim",

				".env.Land.Production.Node",

				".env.Land.Production.Extensions",

				".env.Land.Production.Telemetry",

				".env.Land.Production.Diagnostics",

				".env.Land.Production.Bundled",

				".env.Land.Production.Shim",

				"Target/Knowledge.redb#Contract.Command",

				"Target/Knowledge.redb#Inventory.Menu",

				"Target/Knowledge.redb#Inventory.Keybinding",

				"Target/Knowledge.redb#Upstream.Contribution",

				"Element/Mountain/Configuration/LanguageAssociations.json",

				"Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/SyntaxHighlighting/Languages.rs",

				"Element/Mountain/tauri.conf.json",

				"LandBuildDate/LandBuildKind/LandBuildPlatform/LandBuildFeatures environment variables",
			],

			Outputs: &[
				"Element/Common/TypeScript/Generated/ProductIdentity.ts",

				"Element/Common/TypeScript/Generated/ProductIdentity/Constants.ts",

				"Element/Common/Configuration/Source/Generated/ProductIdentity.rs",

				"Element/Common/Configuration/Source/Generated/BuildInfo.rs",

				"Element/Common/TypeScript/Generated/BuildInfo.ts",

				"Documentation/Generated/BuildInfo.md",

				"Element/Mountain/tauri.conf.json",

				"Element/Common/Configuration/Source/Generated/IdentifierVocabulary.rs",

				"Element/Common/Configuration/Source/Generated/ContextKey.rs",

				"Element/Common/TypeScript/Generated/ContextKey.ts",

				"Target/Knowledge.redb#DerivedIdentifierVocabulary",

				"Element/Mountain/Target/release/product.json",

				"Element/Mountain/Target/debug/product.json",

				"Element/Sky/Target/product.json",

				"Target/release/product.json",

				"Target/debug/product.json",
			],

			Renderer: "tsrs",

			Effect: "Emit the typed identity module (Common TypeScript + Rust, including the product gallery constants), the BuildInfo Rust/TS/Docs/Tauri projections and the folded identifier-vocabulary Rust module, publish DerivedIdentifierVocabulary rows to Target/Knowledge.redb, fan product.json copies into the runtime targets and return whether any output changed",

			Gate: "CodegenCheck",

			Verb: "Identity",

			Renderers: &[
				"Element/Maintain/CodegenIdentity/Source/Identity/Fn.rs",

				"Element/Maintain/CodegenIdentity/Source/Identity/Vocabulary/Render.rs",

				"Element/Maintain/CodegenIdentity/Source/Identity/Render/Render.rs",

				"Element/Maintain/CodegenIdentity/Source/Identity/Render/Rust.rs",

				"Element/Maintain/CodegenIdentity/Source/Identity/Render/Pretty.rs",

				"Element/Maintain/CodegenIdentity/Source/Identity/Render/Constant.rs",

				"Element/Maintain/CodegenIdentity/Source/Identity/BuildInfo/Emit.rs",

				"Substrate/Identity/Source/BuildInfo/Render/Rust.rs",

				"Substrate/Identity/Source/BuildInfo/Render/TypeScript.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},

		Generator {
			ID: "Maintain.Codegen.Sync",

			Owner: "Maintain",

			Producer: "Maintain Codegen Sync",

			Source: "Element/Maintain/CodegenSync/Source/Sync.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.Sync/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen Sync",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",

			Model: "Common::IPC::{Channel,SkyEvent,Route} rows plus the Wind/Sky/Mountain handler and discard vocabularies",

			Inputs: &[
				"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",

				"Element/Common/Configuration/Source/Workbench/IPC/SkyEvent.rs",

				"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Alias.rs",

				"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/StockChannel.rs",

				"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Tier.rs",

				"Target/Knowledge.redb#Contract.Channel",

				"Target/Knowledge.redb#Contract.Schema",

				"Target/Knowledge.redb#DerivedProtocol",

				"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/NativeHost/Router.rs",

				"Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol/GenericNotification/Dispatcher.rs",

				"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/Secrets/CreateEffect.rs",

				"Element/Common/Configuration/Source/Workbench/IPC/Channel/Test/Support/Aliases.rs",

				"Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs",

				"Substrate/Store/Source/Foundation/Vocabulary.rs",

				"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers",

				"Element/Mountain/Configuration/Source",

				"Element/Sky/Source",

				"Element/Vine/Configuration/Source",

				"Element/Maintain/CodegenSync/Source/Sync/SkyChannels.ts",

				"Element/Maintain/CodegenSync/Source/Sync/ChannelEvent.ts",

				"Element/Maintain/DeriveChannel/Source/Sync/ChannelRouteMap.ts",

				"Element/Maintain/CodegenSync/Source/Sync/Defines.ts",
			],

			Outputs: &[
				"Element/Mountain/Configuration/Source/IPC/Generated/HandlerRegistry.rs",

				"Element/Sky/Source/Function/Generated/SkyChannels.ts",

				"Element/Wind/Source/IPC/SkyEvent.ts",

				"Element/Wind/Source/IPC/Channel.ts",

				"Element/Wind/Source/IPC/Channel.Constants.ts",

				"Element/Wind/Source/IPC/Channel.Table.ts",

				"Element/Wind/Source/IPC/Generated/ChannelEvent.ts",

				"Element/Wind/Source/IPC/ChannelRouteMap.ts",

				"Element/Wind/Source/Configuration/Defines.ts",

				"Element/Mountain/Configuration/Source/IPC/Generated/DiscardVocabulary.rs",
			],

			Renderer: "tsrs",

			Effect: "Render and write the eight IPC and registry artefacts (the channel mirror emits Channel.ts, Channel.Constants.ts and Channel.Table.ts) when their bytes differ",

			Gate: "CodegenCheck",

			Verb: "Sync",

			Renderers: &[
				"Element/Maintain/CodegenSync/Source/Sync.rs",

				"Element/Maintain/CodegenSync/Source/Sync/Mirror/Render.rs",

				"Element/Maintain/CodegenSync/Source/Sync/Vocabulary/WireOwner/Render.rs",

				"Element/Maintain/CodegenSync/Source/Sync/Vocabulary/Handler/Render.rs",

				"Element/Maintain/CodegenSync/Source/Sync/Vocabulary/Discard/Render.rs",

				"Element/Maintain/CodegenSync/Source/Sync/Vocabulary/Define/Render.rs",

				"Element/Maintain/CodegenSync/Source/Sync/Registry/Channel/Render.rs",

				"Element/Maintain/CodegenSync/Source/Sync/Registry/ChannelEvent/Render.rs",

				"Element/Maintain/CodegenSync/Source/Sync/Registry/SkyChannel/Render.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},

		Generator {
			ID: "Maintain.Codegen.Contract",

			Owner: "Maintain",

			Producer: "Maintain",

			Source: "Element/Maintain/CodegenEngine/Source/Engine/Contract.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.Contract/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen Contract",

			Policy: "Mixed",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",

			Model: "Derive::IPC::Project::Operation::Operation for the pinned diskFileSystemProviderClient.stat operation",

			Inputs: &[
				"Dependency/Microsoft/Dependency/Editor/src/vs/platform/files/common/diskFileSystemProviderClient.ts",
			],

			Outputs: &[
				"Target/Knowledge/Plan/IPC.redb",

				"Target/Knowledge/Plan/IPCStat.ts",

				"Element/Wind/Source/Service/Generated/IPCStat.ts",
			],

			Renderer: "tsrs",

			Effect: "Record the IPC operation plan and write its TypeScript projection and export receipt",

			Gate: "CodegenCheck",

			Verb: "Contract",

			Renderers: &[
				"Element/Maintain/CodegenEngine/Source/Engine/Contract.rs",

				"Element/Maintain/CodegenContract/Source/Contract/Render.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},

		Generator {
			ID: "Maintain.Codegen.Tier",

			Owner: "Maintain",

			Producer: "Maintain Codegen Tier",

			Source: "Element/Maintain/CodegenTier/Source/Output/Tier.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.Tier/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen Tier",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",

			Model: "CodegenTier::Output::Tier::Table::Capability rows (name, allowed values, default)",

			Inputs: &[
				"Element/Maintain/CodegenTier/Source/Tier.ts",

				"Element/Maintain/FeatureCore/Source/Registry.rs",
			],

			Outputs: &["Element/Wind/Source/Utility/Tier.ts"],

			Renderer: "tsrs",

			Effect: "Emit the Wind tier mirror from the capability table",

			Gate: "CodegenCheck",

			Verb: "Tier",

			Renderers: &[
				"Element/Maintain/CodegenTier/Source/Output/Tier.rs",

				"Element/Maintain/CodegenTier/Source/Output/Tier/Render.rs",
			],

			Mechanism: Mechanism::Syntactic,

			Language: Language::TypeScript,
		},

		Generator {
			ID: "Maintain.Codegen.DirectoryFence",

			Owner: "Maintain",

			Producer: "Maintain Codegen DirectoryFence",

			Source: "Element/Maintain/CodegenDirectoryFence/Source/DirectoryFence/Fn.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.DirectoryFence/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen DirectoryFence",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",

			Model: "Runtime::Walk::Skip::Build::Const, Dependency::Const, Generated::Const and Cache::Const",

			Inputs: &[
				"Element/Maintain/Runtime/Source/Runtime/Walk/Skip/Build.rs",

				"Element/Maintain/Runtime/Source/Runtime/Walk/Skip/Dependency.rs",

				"Element/Maintain/Runtime/Source/Runtime/Walk/Skip/Generated.rs",

				"Element/Maintain/Runtime/Source/Runtime/Walk/Skip/Cache.rs",
			],

			Outputs: &[
				"Element/Maintain/Configuration/Source/Gate/Shell/Skip.rs",

				"Element/Maintain/RunWatcher/Source/Skip.rs",

				"Element/Exchange/Configuration/Source/Atlas/Skip.rs",
			],

			Renderer: "Raw",

			Effect: "Project the three per-owner directory fences from the one shared Runtime::Walk::Skip owner",

			Gate: "CodegenCheck",

			Verb: "DirectoryFence",

			Renderers: &[
				"Element/Maintain/CodegenDirectoryFence/Source/DirectoryFence/Fn.rs",

				"Element/Maintain/CodegenDirectoryFence/Source/DirectoryFence/Render.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},

		Generator {
			ID: "Maintain.Codegen.Reverse",

			Owner: "Maintain",

			Producer: "Maintain Codegen Reverse",

			Source: "Element/Maintain/CodegenReverse/Source/Reverse/Fn.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.Reverse/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen Reverse",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",

			Model: "DeriveReverse::Reverse::Project::Derived rows: the route rows plus the ExtHost protocol projection selected from the Rest Store::Contract::Proxy and Store::Contract::Schema rows",

			Inputs: &[
				"Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts (authored sections)",

				"Element/Mountain/Configuration/Source",

				"Target/Knowledge.redb#Contract.Proxy",

				"Target/Knowledge.redb#Contract.Schema",
			],

			Outputs: &[
				"Element/Cocoon/Source/Protocol/Generated/ReverseRoutes.ts",

				"Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts#RouteFacts",

				"Element/Cocoon/Source/Protocol/Generated/ReverseAdapters.ts",

				"Element/Cocoon/Source/Protocol/Generated/ReverseProtocol.ts",
			],

			Renderer: "tsrs",

			Effect: "Render the reverse route manifest, the typed reverse route adapters and the ExtHost protocol projection, and splice the generated RouteFacts section into the authored policy",

			Gate: "CodegenCheck",

			Verb: "Reverse",

			Renderers: &[
				"Element/Maintain/CodegenReverse/Source/Reverse/Fn.rs",

				"Element/Maintain/CodegenReverse/Source/Reverse/Render.rs",

				"Element/Maintain/CodegenReverse/Source/Reverse/RenderAdapters.rs",

				"Element/Maintain/CodegenReverse/Source/Reverse/RenderProtocol.rs",

				"Element/Maintain/CodegenReverse/Source/Reverse/RenderPolicy.rs",
			],

			Mechanism: Mechanism::Syntactic,

			Language: Language::TypeScript,
		},

		Generator {
			ID: "Maintain.Codegen.Services",

			Owner: "Maintain",

			Producer: "Maintain Codegen Services",

			Source: "Element/Maintain/CodegenServices/Source/Services/Run.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.Services/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen Services",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",

			Model: "typed CodegenServices::Services::Record::Manifest table plus Rest service and schema facts",

			Inputs: &[
				"Element/Maintain/CodegenServices/Source/Services/Record/Manifest.rs",

				"Target/Knowledge.redb#Contract.Service",

				"Target/Knowledge.redb#Contract.Schema",
			],

			Outputs: &[
				"Element/Sky/Source/Function/Sky/Bridge/Services.d.ts",

				"Element/Sky/Source/Function/Sky/Bridge/Services.Registry.ts",

				"Element/Sky/Source/Function/Sky/Bridge/Services.Table.ts",

				"Element/Common/Configuration/Source/Generated/ServiceRegistry.rs",
			],

			Renderer: "tsrs",

			Effect: "Render the Sky bridge service-bag declarations, compact service keys/reader registry and lazy service row table from the manifest and facts",

			Gate: "CodegenCheck",

			Verb: "Services",

			Renderers: &[
				"Element/Maintain/CodegenServices/Source/Services/Run.rs",

				"Element/Maintain/CodegenServices/Source/Services/Render.rs",

				"Element/Maintain/CodegenServices/Source/Services/Registry/RenderRust.rs",

				"Element/Maintain/CodegenServices/Source/Services/Registry/RenderTypeScript.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},

		Generator {
			ID: "Maintain.Codegen.Transport",

			Owner: "Maintain",

			Producer: "Maintain Codegen Transport",

			Source: "Element/Maintain/CodegenTransport/Source/Output/Transport.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.Transport/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen Transport",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",

			Model: "Common::Transport::Manifest::Entry rows derived by DeriveTransport::Transport from the Rest facts, Common IPC/SkyEvent registries, the derived ExtHostRPC protocol rows (Target/Knowledge.redb#DerivedProtocol), the derived MainThreadProtocol rows (Target/Knowledge.redb#DerivedMainThreadProtocol), the Common Domain Route tables, Maintain ReverseRoutes, HandlerRegistry, EffectClaims and ChannelServer CHANNELS",

			Inputs: &[
				"Target/Knowledge.redb#Contract.Channel",

				"Target/Knowledge.redb#Contract.Command",

				"Target/Knowledge.redb#Contract.Proxy",

				"Target/Knowledge.redb#Contract.Schema",

				"Target/Knowledge.redb#Contract.Service",

				"Target/Knowledge.redb#Inventory.Surface",

				"Target/Knowledge.redb#Lifecycle.Event",

				"Target/Knowledge.redb#Upstream.EffectClaim",

				"Target/Knowledge.redb#Upstream.EffectClaimSnapshot",

				"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",

				"Element/Common/Configuration/Source/Workbench/IPC/SkyEvent.rs",

				"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Alias.rs",

				"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Predicate.rs",

				"Target/Knowledge.redb#DerivedProtocol",

				"Target/Knowledge.redb#DerivedMainThreadProtocol",

				"Element/Common/Configuration/Source/Domain/Route/Presets.rs",

				"Element/Common/Configuration/Source/Domain/Route/Profiles.rs",

				"Element/Common/Configuration/Source/Domain/Route/Overlays.rs",

				"Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts",

				"Element/Mountain/Configuration/Source",

				"Element/Mountain/Configuration/Source/IPC/Generated/HandlerRegistry.rs",

				"Element/Mountain/Configuration/Source/IPC/ChannelServer/Registry/Channels.rs",
			],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Transport/Manifest.rs",

				"Element/Mountain/Configuration/Generated/Transport/SurfaceDescriptor.rs",

				"Element/Wind/Source/Transport/Generated/SurfaceDescriptor.ts",

				"Element/Common/Configuration/Source/Generated/TypeDescriptorCatalog.rs",
			],

			Renderer: "tsrs",

			Effect: "Render the Rust transport manifest table and the canonical Rust and TypeScript SurfaceDescriptor projection (including SkyEvent, SwallowPolicy, Reverse and DisablePolicy policy rows) from the derived model when their bytes differ",

			Gate: "CodegenCheck",

			Verb: "Transport",

			Renderers: &[
				"Element/Maintain/CodegenTransport/Source/Output/Transport.rs",

				"Element/Maintain/CodegenTransport/Source/Output/Transport/Rust/RenderRust.rs",

				"Element/Maintain/DeriveTransport/Source/Transport/Project/SurfaceDescriptor.rs",

				"Element/Maintain/DeriveTransport/Source/Transport/Project/SurfaceGraph.rs",

				"Element/Maintain/DeriveTransport/Source/Transport/Project/Process.rs",

				"Element/Maintain/DeriveTransport/Source/Transport/Project/TypeShape.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},

		Generator {
			ID: "Maintain.Functionality",

			Owner: "Maintain",

			Producer: "Maintain Functionality",

			Source: "Element/Maintain/Configuration/Source/Derivation/Functionality.rs",

			Version: "functionality/1",

			Schema: "Land.Derived.FunctionalityRegistry/2",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Derivations Emit --Only Maintain.Functionality",

			Policy: "Mixed",

			Certificate_Policy: "GateOnly",

			Status: "Registered",

			Model: "Maintain::Functionality::Catalog projected into canonical FunctionalityRegistry Container rows, typed Rust/TypeScript projections and Store::Derived::FunctionalityRegistry publication",

			Inputs: &[
				"Element/Maintain/Configuration/Source/Functionality.rs",

				"Element/Maintain/Configuration/Source/Functionality",

				"Element/Maintain/Configuration/Source/Derivation/Functionality.rs",

				"Element/Maintain/Configuration/Source/Derivation/Functionality/Projection.rs",

				"Element/Maintain/GeneratorRegistry/Source/Library.rs",

				"Element/Maintain/Configuration/Source/Registry.rs",

				"Element/Maintain/Configuration/Source/Gate/Checks.rs",

				"Element/Maintain/VerificationMatrix/Source/Registry.rs",

				"Substrate/Carrier/Source/FunctionalityModel.rs",

				"Substrate/Carrier/Source/ContractModel.rs",
			],

			Outputs: &[
				"Element/Maintain/Configuration/Generated/FunctionalityRegistry.rs",

				"Element/Maintain/Configuration/Generated/FunctionalityRegistry.ts",

				"Target/Knowledge.redb#DerivedFunctionalityRegistry",
			],

			Renderer: "quote!",

			Effect: "Emit the typed Rust and TypeScript FunctionalityRegistry projections and publish the canonical FunctionalityRegistry derived rows when their bytes differ",

			Gate: "FunctionalityRegistryCheck",

			Verb: "",

			Renderers: &[
				"Element/Maintain/Configuration/Source/Derivation/Functionality/Projection.rs",

				"Element/Maintain/Configuration/Source/Derivation/Functionality.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},

		Generator {
			ID: "Maintain.GroveAPIBridge",

			Owner: "Maintain",

			Producer: "Maintain GroveAPIBridge",

			Source: "Element/Maintain/Configuration/Source/Derivation/GroveAPIBridge.rs",

			Version: "grove-api-bridge/1",

			Schema: "Land.Derived.GroveAPIBridgeRows/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Derivations Emit --Only Maintain.GroveAPIBridge",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",

			Model: "Store::Upstream::VSCodeDTSSurface rows and typed Grove APIBridge policy rows projected into the Grove BuiltinMethods generated projection",

			Inputs: &[
				"Target/Knowledge.redb#Upstream.VSCodeDTSSurface",

				"Element/Maintain/Configuration/Source/Derivation/GroveAPIBridge.rs",

				"Element/Maintain/Configuration/Source/Derivation/GroveAPIBridge/Policy.rs",
			],

			Outputs: &[
				"Element/Grove/Configuration/Generated/BuiltinMethods.rs",
			],

			Renderer: "Quote",

			Effect: "Emit the Grove built-in API method rows (upstream vscode.d.ts surface facts plus typed policy) as the generated BuiltinMethods projection when its bytes differ",

			Gate: "derivations",

			Verb: "",

			Renderers: &[
				"Element/Maintain/Configuration/Source/Derivation/GroveAPIBridge.rs",

				"Element/Maintain/Configuration/Source/Derivation/GroveAPIBridge/Policy.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},

		Generator {
			ID: "Maintain.Build.Mountain.Environment",

			Owner: "Maintain",

			Producer: "Mountain Build",

			Source: "Element/Mountain/Composition/Configuration/Source/Config/Environment.rs",

			Version: "1.0.0",

			Schema: "Land.Mountain.Environment/1",

			Certificate: "",

			Regen: "cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy: "DirectiveOnly",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",

			Model: "Compositional::Environment::Prewarm rows for Hosted::Environment::Registry Scope::Baked build-only inputs over the resolved environment, resolved through Hosted::Environment::Baked::Snapshot",

			Inputs: &[
				"Resolved .env.Land* environment",

				"Discovered environment keys",

				".env.Land",

				".env.Land.Production",

				".env.Land.Node",

				".env.Land.Extensions",

				".env.Land.Telemetry",

				".env.Land.Diagnostics",

				".env.Land.Bundled",

				".env.Land.Shim",

				".env.Land.Production.Node",

				".env.Land.Production.Extensions",

				".env.Land.Production.Telemetry",

				".env.Land.Production.Diagnostics",

				".env.Land.Production.Bundled",

				".env.Land.Production.Shim",

				"Element/Common/Configuration/Source/Runtime/Environment/Keys/Caller.rs",

				"Substrate/Compositional/Source/Environment.md",
			],

			Outputs: &[],

			Renderer: "Raw",

			Effect: "Emit environment build directives and write the OUT_DIR environment snapshot table consumed through Hosted::Environment::Baked",

			Gate: "MountainSourceGeneratedCheck",

			Verb: "",

			Renderers: &[
				"Element/Mountain/Composition/Configuration/Source/Config/Environment.rs",
			],

			Mechanism: Mechanism::Config,

			Language: Language::Other,
		},

		Generator {
			ID: "Maintain.Build.Mountain.EditorModel",

			Owner: "Maintain",

			Producer: "Mountain Build",

			Source: "Element/Mountain/Composition/Configuration/Source/Model.rs",

			Version: "1.0.0",

			Schema: "Land.Mountain.EditorModel/1",

			Certificate: "",

			Regen: "cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",

			Model: "Lower::Lowering::Entry::Plan::Fn over the Editor plan record in Knowledge.redb",

			Inputs: &[
				"Target/Knowledge.redb#Build.Plan.Editor",

				"Element/Mountain/Lower/Configuration/Source",

				"Element/Mountain/Composition/Configuration/Source/Model/Header/EditorModel.md",
			],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Rest/EditorModel.rs",
			],

			Renderer: "Raw",

			Effect: "Lower the Editor plan and write EditorModel.rs",

			Gate: "MountainSourceGeneratedCheck",

			Verb: "",

			Renderers: &[
				"Element/Mountain/Composition/Configuration/Source/Model.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},

		Generator {
			ID: "Maintain.Build.Mountain.TrackModel",

			Owner: "Maintain",

			Producer: "Mountain Build",

			Source: "Element/Mountain/Composition/Configuration/Source/Model.rs",

			Version: "1.0.0",

			Schema: "Land.Mountain.TrackModel/1",

			Certificate: "",

			Regen: "cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",

			Model: "Lower::Track model derived from the Mountain source tree",

			Inputs: &[
				"Element/Mountain/Lower/Configuration/Source",

				"Element/Mountain/Configuration/Source",

				"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest",

				"Element/Mountain/Composition/Configuration/Source/Model/Header/TrackModel.md",
			],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Rest/TrackModel.rs",
			],

			Renderer: "Raw",

			Effect: "Derive the track registration table and write TrackModel.rs",

			Gate: "TrackModelCheck",

			Verb: "",

			Renderers: &[
				"Element/Mountain/Composition/Configuration/Source/Model.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},

		Generator {
			ID: "Maintain.Build.Mountain.Cfg",

			Owner: "Maintain",

			Producer: "Mountain Build",

			Source: "Element/Mountain/Composition/Configuration/Source/Config/Cfg.rs",

			Version: "1.0.0",

			Schema: "Land.Mountain.Cfg/1",

			Certificate: "",

			Regen: "cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy: "DirectiveOnly",

			Certificate_Policy: "DirectiveOnly",

			Status: "Legacy",

			Model: "Constructive::Emit::Emit_Cfg_Flags over the active rails in Knowledge.redb",

			Inputs: &[
				"Target/Knowledge.redb#Contract.Selection",

				"Target/Knowledge.redb#Contract.Capability",

				"Target/Knowledge.redb#Contract.Composition",

				"Target/Knowledge.redb#Contract.Route",

				"Target/Knowledge.redb#Flow.Rail",

				"Target/Knowledge.redb#Projection.Subscription",

				"Substrate/Store/Source/Contract/Capability/Defaults_Decl.rs",

				"Substrate/Store/Source/Contract/Composition/Defaults_Decl.rs",

				"Substrate/Store/Source/Contract/Constraint/Defaults_Decl.rs",

				"Substrate/Store/Source/Contract/Selection/Defaults_Decl.rs",
			],

			Outputs: &[],

			Renderer: "Raw",

			Effect: "Fold the cfg and check-cfg directives into the build record",

			Gate: "MountainSourceGeneratedCheck",

			Verb: "",

			Renderers: &[
				"Element/Mountain/Composition/Configuration/Source/Config/Cfg.rs",
			],

			Mechanism: Mechanism::Config,

			Language: Language::Other,
		},

		Generator {
			ID: "Maintain.Build.Mountain.Agent",

			Owner: "Maintain",

			Producer: "Mountain Build",

			Source: "Element/Mountain/Composition/Configuration/Source/Fact/Agent/Fn.rs",

			Version: "1.0.0",

			Schema: "Land.Mountain.Agent/1",

			Certificate: "",

			Regen: "cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",

			Model: "Common::Agent::Directory::Row joined with Common::Agent::Directory policy",

			Inputs: &[
				"Target/Knowledge.redb#Upstream.PromptLocation",

				"Element/Common/Configuration/Source/Domain/Agent/Directory/Table/Rules.rs",

				"Element/Common/Configuration/Source/Domain/Agent/Directory/Table/Extras.rs",

				"Element/Common/Configuration/Source/Domain/Agent/Directory/Table/Origin_Extras.rs",

				"Element/Common/Configuration/Source/Domain/Agent/Directory/Toggle/Toggle_MCP.rs",
			],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Rest/AgentDirectories.rs",
			],

			Renderer: "Raw",

			Effect: "Write the agent directory module",

			Gate: "MountainSourceGeneratedCheck",

			Verb: "",

			Renderers: &[
				"Element/Mountain/Composition/Configuration/Source/Fact/Agent/Fn.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},

		Generator {
			ID: "Maintain.Build.Mountain.Constants",

			Owner: "Maintain",

			Producer: "Mountain Build",

			Source: "Element/Mountain/Composition/Configuration/Source/Fact/Constants/Fn.rs",

			Version: "1.0.0",

			Schema: "Land.Mountain.Constants/1",

			Certificate: "",

			Regen: "cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",

			Model: "Rest::Fact::Constants::Row projected to the selected Rust consts",

			Inputs: &["Target/Knowledge.redb#Upstream.Constant"],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Rest/Constants.rs",
			],

			Renderer: "Raw",

			Effect: "Write the selected upstream constants",

			Gate: "MountainSourceGeneratedCheck",

			Verb: "",

			Renderers: &[
				"Element/Mountain/Composition/Configuration/Source/Fact/Constants/Fn.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},

		Generator {
			ID: "Maintain.Build.Mountain.TauriConfig",

			Owner: "Maintain",

			Producer: "Mountain Build",

			Source: "Element/Mountain/Composition/Configuration/Source/Fact/TauriConfig/Fn.rs",

			Version: "1.0.0",

			Schema: "Land.Mountain.TauriConfig/1",

			Certificate: "",

			Regen: "cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",

			Model: "Common::TauriConfig::Row projected to the selected Rust consts",

			Inputs: &["Target/Knowledge.redb#Upstream.TauriConfig"],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Rest/TauriConfig.rs",
			],

			Renderer: "Raw",

			Effect: "Write the Tauri configuration constants",

			Gate: "MountainSourceGeneratedCheck",

			Verb: "",

			Renderers: &[
				"Element/Mountain/Composition/Configuration/Source/Fact/TauriConfig/Fn.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},

		Generator {
			ID: "Maintain.Build.Mountain.Lifecycle",

			Owner: "Maintain",

			Producer: "Mountain Build",

			Source: "Element/Mountain/Composition/Configuration/Source/Fact/Lifecycle/Fn.rs",

			Version: "1.0.0",

			Schema: "Land.Mountain.Lifecycle/1",

			Certificate: "",

			Regen: "cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",

			Model: "Common::LifecyclePhase::Row projected to u8 consts",

			Inputs: &["Target/Knowledge.redb#Upstream.LifecyclePhase"],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Rest/Lifecycle.rs",
			],

			Renderer: "Raw",

			Effect: "Write the lifecycle phase constants",

			Gate: "MountainSourceGeneratedCheck",

			Verb: "",

			Renderers: &[
				"Element/Mountain/Composition/Configuration/Source/Fact/Lifecycle/Fn.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},

		Generator {
			ID: "Maintain.Build.Mountain.ExpandedRegistries",

			Owner: "Maintain",

			Producer: "Model from Knowledge.redb",

			Source: "Element/Mountain/Composition/Configuration/Source/Registry.rs",

			Version: "1.0.0",

			Schema: "Land.Mountain.ExpandedRegistries/1",

			Certificate: "",

			Regen: "cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",

			Model: "Constructive::Emit::Expanded_Registries (Terminal table)",

			Inputs: &[
				"Target/Knowledge.redb#Contract.Command",

				"Target/Knowledge.redb#Lifecycle.Terminal",
			],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Rest/Terminals.rs",
			],

			Renderer: "Raw",

			Effect: "Write the expanded-only terminal registry table",

			Gate: "MountainSourceGeneratedCheck",

			Verb: "",

			Renderers: &[
				"Element/Mountain/Composition/Configuration/Source/Registry.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},

		Generator {
			ID: "Maintain.Build.Mountain.Registries",

			Owner: "Maintain",

			Producer: "Model from Knowledge.redb",

			Source: "Element/Mountain/Composition/Configuration/Source/Registry.rs",

			Version: "1.0.0",

			Schema: "Land.Mountain.Registries/1",

			Certificate: "",

			Regen: "cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",

			Model: "Constructive::Emit::Registries settled registry set",

			Inputs: &[
				"Target/Knowledge.redb#Contract.Condition",

				"Target/Knowledge.redb#Knowledge.Mined",

				"Target/Knowledge.redb#Projection.Consumer",

				"Target/Knowledge.redb#Contract.Schema",

				"Target/Knowledge.redb#Contract.Service",

				"Target/Knowledge.redb#Interface.Boundary",

				"Target/Knowledge.redb#Contract.Channel",

				"Target/Knowledge.redb#Contract.Proxy",

				"Target/Knowledge.redb#Interface.ExtensionPoint",

				"Target/Knowledge.redb#Lifecycle.StateFamily",

				"Target/Knowledge.redb#Inventory.Menu",

				"Target/Knowledge.redb#Interface.Host",

				"Target/Knowledge.redb#Interface.Host.Declaration.Entry",

				"Target/Knowledge.redb#Contract.Capability",

				"Target/Knowledge.redb#Interface.Extension",

				"Target/Knowledge.redb#Inventory.Keybinding",

				"Target/Knowledge.redb#Projection.Requirement",

				"Target/Knowledge.redb#Flow.Hook",

				"Target/Knowledge.redb#Contract.Composition",

				"Target/Knowledge.redb#Contract.Selection",

				"Target/Knowledge.redb#Flow.Rail",

				"Target/Knowledge.redb#Projection.Subscription",

				"Target/Knowledge.redb#Flow.Connection",

				"Target/Knowledge.redb#Build.Freeze",

				"Target/Knowledge.redb#Build.Lock",

				"Target/Knowledge.redb#Projection.View",

				"Target/Knowledge.redb#Knowledge.Concept",

				"Target/Knowledge.redb#Projection.Column",

				"Target/Knowledge.redb#Projection.Filter",

				"Target/Knowledge.redb#Projection.Listener",

				"Target/Knowledge.redb#Projection.Index",
			],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Rest/Conditions.rs",

				"Element/Mountain/Configuration/Generated/Rest/Mined.rs",

				"Element/Mountain/Configuration/Generated/Rest/Consumers.rs",

				"Element/Mountain/Configuration/Generated/Rest/Schemas.rs",

				"Element/Mountain/Configuration/Generated/Rest/Services.rs",

				"Element/Mountain/Configuration/Generated/Rest/Boundaries.rs",

				"Element/Mountain/Configuration/Generated/Rest/Channels.rs",

				"Element/Mountain/Configuration/Generated/Rest/Proxies.rs",

				"Element/Mountain/Configuration/Generated/Rest/ExtensionPoints.rs",

				"Element/Mountain/Configuration/Generated/Rest/StateFamilies.rs",

				"Element/Mountain/Configuration/Generated/Rest/Menus.rs",

				"Element/Mountain/Configuration/Generated/Rest/Hosts.rs",

				"Element/Mountain/Configuration/Generated/Rest/HostEntries.rs",

				"Element/Mountain/Configuration/Generated/Rest/Capabilities.rs",

				"Element/Mountain/Configuration/Generated/Rest/Extensions.rs",

				"Element/Mountain/Configuration/Generated/Rest/Keybindings.rs",

				"Element/Mountain/Configuration/Generated/Rest/Requirement.rs",

				"Element/Mountain/Configuration/Generated/Rest/Hooks.rs",

				"Element/Mountain/Configuration/Generated/Rest/Compositions.rs",

				"Element/Mountain/Configuration/Generated/Rest/Selections.rs",

				"Element/Mountain/Configuration/Generated/Rest/Rails.rs",

				"Element/Mountain/Configuration/Generated/Rest/Subscriptions.rs",

				"Element/Mountain/Configuration/Generated/Rest/Connections.rs",

				"Element/Mountain/Configuration/Generated/Rest/Freezes.rs",

				"Element/Mountain/Configuration/Generated/Rest/Locks.rs",

				"Element/Mountain/Configuration/Generated/Rest/Views.rs",

				"Element/Mountain/Configuration/Generated/Rest/Concepts.rs",

				"Element/Mountain/Configuration/Generated/Rest/Columns.rs",

				"Element/Mountain/Configuration/Generated/Rest/Filters.rs",

				"Element/Mountain/Configuration/Generated/Rest/Listeners.rs",

				"Element/Mountain/Configuration/Generated/Rest/Indexes.rs",

				"Element/Mountain/Configuration/Generated/Rest/Settlement.rs",
			],

			Renderer: "Raw",

			Effect: "Fold, expand and fold the registry set until it settles, then write the settled tables and receipt",

			Gate: "MountainSourceGeneratedCheck",

			Verb: "",

			Renderers: &[
				"Element/Mountain/Composition/Configuration/Source/Registry.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},

		Generator {
			ID: "Maintain.Build.Mountain.Commands",

			Owner: "Maintain",

			Producer: "Model from Knowledge.redb",

			Source: "Element/Mountain/Composition/Configuration/Source/Fact/Commands/Fn.rs",

			Version: "1.0.0",

			Schema: "Land.Mountain.Commands/1",

			Certificate: "",

			Regen: "cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",

			Model: "Rest::Fact::Commands::Row rows",

			Inputs: &["Target/Knowledge.redb#Contract.Command"],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Rest/Commands.rs",
			],

			Renderer: "Raw",

			Effect: "Write the command table",

			Gate: "MountainSourceGeneratedCheck",

			Verb: "",

			Renderers: &[
				"Element/Mountain/Composition/Configuration/Source/Fact/Commands/Fn.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},

		Generator {
			ID: "Maintain.Build.Mountain.Tauri",

			Owner: "Maintain",

			Producer: "Mountain Build",

			Source: "Element/Mountain/Composition/Configuration/Source/Tauri/Configure_Tauri.rs",

			Version: "1.0.0",

			Schema: "Land.Mountain.Tauri/1",

			Certificate: "",

			Regen: "cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy: "BuildOnly",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",

			Model: "The Sky static application tree materialized into the embedded frontend",

			Inputs: &[
				"Element/Mountain/tauri.conf.json",

				"Element/Mountain/Cargo.toml",

				"Element/Mountain/Proto/Vine.proto",

				"Element/Cocoon/Target/Bootstrap/Implementation/Cocoon",

				"Substrate/Store/Source/Interface/Host/Declaration/Entry.rs",

				"Element/Sky/Target",

				"Element/Rest/Target/Microsoft/VSCode/out/vs",

				"Element/Rest/Target/Microsoft/VSCode/extensions",

				"Element/Rest/Target/Microsoft/VSCode/extensions.manifest.json",

				"Element/Rest/Target/Microsoft/VSCode/node_modules.asar",

				"Element/Rest/Target/Microsoft/VSCode/product.json",

				"Element/Rest/Target/Microsoft/VSCode/node_modules",

				"Element/Worker/Target/Worker.js",

				"Element/Worker/Target/Worker",

				"Element/Worker/Target/Telemetry",
			],

			Outputs: &["Element/Sky/Target/Static/Application"],

			Renderer: "Raw",

			Effect: "Materialize the static application tree for the embedded frontend without rewriting the tracked Tauri configuration",

			Gate: "MountainSourceGeneratedCheck",

			Verb: "",

			Renderers: &[
				"Element/Mountain/Composition/Configuration/Source/Tauri/Configure_Tauri.rs",
			],

			Mechanism: Mechanism::Config,

			Language: Language::Other,
		},

		Generator {
			ID: "Maintain.Derive.Implementation",

			Owner: "Maintain",

			Producer: "Maintain Implementation",

			Source: "Element/Maintain/Implementation/Source/Library.rs",

			Version: "1.0.0",

			Schema: "Land.ImplementationState/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Implementation",

			Policy: "BuildOnly",

			Certificate_Policy: "GateOnly",

			Status: "Registered",

			Model: "Land.ImplementationState/1 static snapshot derived from Rest facts, the typed Derived::Surface/Protocol/MainThreadProtocol rows, the Common Domain Route tables, HandlerRegistry, EffectClaims, ReverseRoutes, TrackModel, Relay.ts, Channel/SkyEvent, SkyChannels and Rest surfaces/proxies",

			Inputs: &[
				"Target/Knowledge.redb#Contract.Channel",

				"Target/Knowledge.redb#Contract.Command",

				"Target/Knowledge.redb#Contract.Proxy",

				"Target/Knowledge.redb#Contract.Schema",

				"Target/Knowledge.redb#Contract.Service",

				"Target/Knowledge.redb#Inventory.Surface",

				"Target/Knowledge.redb#Lifecycle.Event",

				"Target/Knowledge.redb#DerivedSurface",

				"Target/Knowledge.redb#DerivedProtocol",

				"Target/Knowledge.redb#DerivedMainThreadProtocol",

				"Target/Knowledge.redb#Upstream.EffectClaim",

				"Target/Knowledge.redb#Upstream.EffectClaimSnapshot",

				"Element/Common/Configuration/Source/Contract/Authentication/DTO.rs",

				"Element/Common/Configuration/Source/Contract/Chat/DTO.rs",

				"Element/Common/Configuration/Source/Contract/Comments/DTO.rs",

				"Element/Common/Configuration/Source/Contract/Configuration/DTO.rs",

				"Element/Common/Configuration/Source/Contract/Debug/DTO.rs",

				"Element/Common/Configuration/Source/Contract/Decoration/DTO.rs",

				"Element/Common/Configuration/Source/Contract/Diagnostic/DTO.rs",

				"Element/Common/Configuration/Source/Contract/Document/DTO.rs",

				"Element/Common/Configuration/Source/Runtime/DTO.rs",

				"Element/Common/Configuration/Source/Workbench/FileSystem/Contract/DTO.rs",

				"Element/Common/Configuration/Source/Workbench/IPC/DTO.rs",

				"Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO.rs",

				"Element/Common/Configuration/Source/Workbench/LanguageModel/DTO.rs",

				"Element/Common/Configuration/Source/Workbench/Localization/DTO.rs",

				"Element/Common/Configuration/Source/Workbench/Notebook/DTO.rs",

				"Element/Common/Configuration/Source/Workbench/Progress/DTO.rs",

				"Element/Common/Configuration/Source/Services/Project/SourceControlManagement/DTO.rs",

				"Element/Common/Configuration/Source/Services/Surface/StatusBar/DTO.rs",

				"Element/Common/Configuration/Source/Services/Project/Storage/DTO.rs",

				"Element/Common/Configuration/Source/Services/Project/Tasks/DTO.rs",

				"Element/Common/Configuration/Source/Services/Quality/Testing/DTO.rs",

				"Element/Common/Configuration/Source/Services/Surface/TreeView/DTO.rs",

				"Element/Common/Configuration/Source/Services/Surface/UserInterface/DTO.rs",

				"Element/Common/Configuration/Source/Services/Surface/Webview/DTO.rs",

				"Element/Common/Configuration/Source/Services/Surface/Window/DTO.rs",

				"Element/Common/Configuration/Source/Services/Project/Workspace/DTO.rs",

				"Element/Common/Configuration/Source/Domain/Route/Routes.rs",

				"Element/Common/Configuration/Source/Domain/Route/Presets.rs",

				"Element/Common/Configuration/Source/Domain/Route/Profiles.rs",

				"Element/Common/Configuration/Source/Domain/Route/Overlays.rs",

				"Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts",

				"Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts",

				"Element/Cocoon/Source/Protocol/Generated/ReverseRoutes.ts",

				"Element/Cocoon/Source/Configuration/Route/Value/RoutePolicies.ts",

				"Element/Wind/Source/IPC/SkyEvent.ts",

				"Element/Wind/Source/IPC/Channel.ts",

				"Element/Vine/Configuration/Source/Route/Table/Routes.rs",

				"Element/Sky/Source/Function/Generated/SkyChannels.ts",

				"Element/Sky/Source",

				"Element/Maintain/CodegenSync/Source/Sync/SkyChannels.ts",

				"Element/Mountain/Configuration/Source",

				"Element/Mountain/Configuration/Source/IPC/Generated/HandlerRegistry.rs",

				"Element/Mountain/Configuration/Source/IPC/ChannelServer/Registry/Channels.rs",

				"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers",

				"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch",

				"Element/Mountain/Configuration/Source/VSCodeAPI",

				"Element/Mountain/Configuration/Source/ExtHostRPC",

				"Element/Mountain/Configuration/Source/VSCode",

				"Element/Mountain/Configuration/Source/Tile/Registry/Tiles.rs",

				"Element/Mountain/Configuration/Source/Binary/IPC/Message/InvokeCommand.rs",

				"Element/Mountain/Configuration/Generated/Rest/TrackModel.rs",

				"Element/Mountain/Configuration/Generated/Transport/Manifest.rs",

				"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",

				"Element/Common/Configuration/Source/Workbench/IPC/Channel",

				"Element/Common/Configuration/Source/Workbench/IPC/SkyEvent.rs",

				"Substrate/Store/Source/Foundation/Vocabulary.rs",

				"Element/Maintain/GeneratorRegistry/Source/Library.rs",

				"Element/Maintain/DeriveDTO/Source/DTO/Manifest",

				"Element/Vine/Configuration/Source",
			],

			Outputs: &["Target/Knowledge.redb#DerivedImplementationState"],

			Renderer: "JSON",

			Effect: "Publish the static implementation-state snapshot as typed Derived::ImplementationState rows in Target/Knowledge.redb",

			Gate: "ImplementationStateCheck",

			Verb: "",

			Renderers: &[
				"Element/Maintain/Implementation/Source/Library.rs",

				"Element/Maintain/Implementation/Source/Implementation/Derive/Fn.rs",
			],

			Mechanism: Mechanism::Macro,

			Language: Language::TypeScript,
		},

		Generator {
			ID: "Maintain.Codegen.DTO",

			Owner: "Maintain",

			Producer: "Maintain Codegen DTO",

			Source: "Element/Maintain/CodegenDTO/Source/Generator/DTO/Fn.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.DTO/1",

			Certificate: "Element/Sky/Source/Generated/DTO/Certificate.json",

			Regen: "cargo run -q -p Maintain -- Codegen DTO",

			Policy: "Mixed",

			Certificate_Policy: "Canonical",

			Status: "Migrated",

			Model: "DeriveDTO::DTO::Project projected to Syntactic::TypeScript::Model::{Type_Decl,Import_Decl} and quote! aliases over the typed DeriveDTO::DTO::Manifest tables (Family, Mapped, Pending, Allow), folded with Contract::{Derive,Render} (typed schema in Contract/Facts.rs) for the cross-language contract codecs emitted as compact positional field rows over the shared CodecRuntime helpers",

			Inputs: &[
				"Element/Maintain/DeriveDTO/Source/DTO/Manifest.rs",

				"Element/Maintain/DeriveDTO/Source/DTO/Manifest",

				"Element/Common/Configuration/Source/Contract/Authentication/DTO.rs",

				"Element/Common/Configuration/Source/Contract/Chat/DTO.rs",

				"Element/Common/Configuration/Source/Contract/Comments/DTO.rs",

				"Element/Common/Configuration/Source/Contract/Configuration/DTO.rs",

				"Element/Common/Configuration/Source/Contract/Debug/DTO.rs",

				"Element/Common/Configuration/Source/Contract/Decoration/DTO.rs",

				"Element/Common/Configuration/Source/Contract/Diagnostic/DTO.rs",

				"Element/Common/Configuration/Source/Contract/Document/DTO.rs",

				"Element/Common/Configuration/Source/Runtime/DTO.rs",

				"Element/Common/Configuration/Source/Workbench/FileSystem/Contract/DTO.rs",

				"Element/Common/Configuration/Source/Workbench/IPC/DTO.rs",

				"Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO.rs",

				"Element/Common/Configuration/Source/Workbench/LanguageModel/DTO.rs",

				"Element/Common/Configuration/Source/Workbench/Localization/DTO.rs",

				"Element/Common/Configuration/Source/Workbench/Notebook/DTO.rs",

				"Element/Common/Configuration/Source/Workbench/Progress/DTO.rs",

				"Element/Common/Configuration/Source/Services/Project/SourceControlManagement/DTO.rs",

				"Element/Common/Configuration/Source/Services/Surface/StatusBar/DTO.rs",

				"Element/Common/Configuration/Source/Services/Project/Storage/DTO.rs",

				"Element/Common/Configuration/Source/Services/Project/Tasks/DTO.rs",

				"Element/Common/Configuration/Source/Services/Quality/Testing/DTO.rs",

				"Element/Common/Configuration/Source/Services/Surface/TreeView/DTO.rs",

				"Element/Common/Configuration/Source/Services/Surface/UserInterface/DTO.rs",

				"Element/Common/Configuration/Source/Services/Surface/Webview/DTO.rs",

				"Element/Common/Configuration/Source/Services/Surface/Window/DTO.rs",

				"Element/Common/Configuration/Source/Services/Project/Workspace/DTO.rs",

				"Element/Common/Configuration/Source/Contract/Authentication/DTO",

				"Element/Common/Configuration/Source/Contract/Chat/DTO",

				"Element/Common/Configuration/Source/Contract/Comments/DTO",

				"Element/Common/Configuration/Source/Contract/Configuration/DTO",

				"Element/Common/Configuration/Source/Contract/Debug/DTO",

				"Element/Common/Configuration/Source/Contract/Diagnostic/DTO",

				"Element/Common/Configuration/Source/Contract/Document/DTO",

				"Element/Common/Configuration/Source/Workbench/FileSystem/Contract/DTO",

				"Element/Common/Configuration/Source/Workbench/IPC/DTO",

				"Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO",

				"Element/Common/Configuration/Source/Workbench/LanguageModel/DTO",

				"Element/Common/Configuration/Source/Workbench/Localization/DTO",

				"Element/Common/Configuration/Source/Workbench/Notebook/DTO",

				"Element/Common/Configuration/Source/Workbench/Progress/DTO",

				"Element/Common/Configuration/Source/Services/Project/SourceControlManagement/DTO",

				"Element/Common/Configuration/Source/Services/Project/Storage/DTO",

				"Element/Common/Configuration/Source/Services/Project/Tasks/DTO",

				"Element/Common/Configuration/Source/Services/Quality/Testing/DTO",

				"Element/Common/Configuration/Source/Services/Surface/TreeView/DTO",

				"Element/Common/Configuration/Source/Services/Surface/UserInterface/DTO",

				"Element/Common/Configuration/Source/Services/Surface/Window/DTO",

				"Element/Common/Configuration/Source/Services/Project/Workspace/DTO",

				"Element/Common/Configuration/Source/Runtime/Environment/Values/DTO/TelemetryConfiguration.rs",

				"Element/Maintain/CodegenContract/Source/Contract.rs",

				"Element/Maintain/CodegenContract/Source/Contract",

				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol.ts",

				"Dependency/Microsoft/Dependency/Editor/src/vs/platform/accessibility/common/accessibility.ts",

				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/shared/tasks.ts",

				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/contrib/testing/common/testTypes.ts",

				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/common/views.ts",

				"Element/Common/Configuration/Source/Services/Project/Storage/DTO/StorageEntry.rs",

				"Element/Common/Configuration/Source/Services/Project/Storage/DTO/StorageChangeEvent.rs",

				"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Dispatch/Sky/Fn.rs",
			],

			Outputs: &[
				"Element/Sky/Source/Generated/DTO",

				"Element/Mountain/Configuration/Generated/DTO",

				"Element/Sky/Source/Generated/DTO/Certificate.json",

				"Element/Common/TypeScript/Generated/Contract/CrossLanguage.ts",

				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Shared.ts",

				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/CodecRuntime.ts",

				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/StatusBar.ts",

				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/SourceControl.ts",

				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Storage.ts",

				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Terminal.ts",

				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Task.ts",

				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Debug.ts",

				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Notebook.ts",

				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Comments.ts",

				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Webview.ts",

				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Authentication.ts",

				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Telemetry.ts",

				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/TreeView.ts",

				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Output.ts",

				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Configuration.ts",

				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Workspace.ts",

				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Chat.ts",

				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Testing.ts",

				"Element/Common/Configuration/Source/Generated/Contract/CrossLanguage.rs",

				"Element/Common/Configuration/Source/Generated/Contract.rs",

				"Target/Knowledge.redb#DerivedCrossLanguage",
			],

			Renderer: "tsrs",

			Effect: "Emit the Sky TypeScript DTO declarations and Mountain Rust DTO aliases plus the folded cross-language contract codecs (shared runtime module, compact codec runtime module, one module per contract family and the compatibility barrel) when their bytes differ, certify the combined domain in one DTO certificate, and publish typed CrossLanguage rows to Target/Knowledge.redb",

			Gate: "DTOParity",

			Verb: "DTO",

			Renderers: &[
				"Element/Maintain/CodegenDTO/Source/Generator/DTO/Fn.rs",

				"Element/Maintain/CodegenDTO/Source/Generator/DTO/RenderRust.rs",

				"Element/Maintain/CodegenDTO/Source/Generator/DTO/RenderTs.rs",

				"Element/Maintain/CodegenDTO/Source/Generator/DTO/Alias/Tokens.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},

		Generator {
			ID: "Maintain.Codegen.MainThreadProtocol",

			Owner: "Maintain",

			Producer: "Maintain Codegen MainThreadProtocol",

			Source: "Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocol.rs",

			Version: "1.0.0",

			Schema: "Land.MainThreadProtocolTable/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen MainThreadProtocol",

			Policy: "Mixed",

			Certificate_Policy: "GateOnly",

			Status: "Registered",

			Model: "Rest protocol fact Target/Knowledge.redb#Upstream.VSCodeProtocol plus the typed CodegenMainThreadProtocol::MainThreadProtocol::Policy owner (wire overrides, legacy rows, reviewed shapes, ownership rules, payload mappings); emits every MainThread method row plus all 89 upstream MainThread* shape metadata rows (including the three method-less shapes) and the canonical MainContext digest",

			Inputs: &[
				"Target/Knowledge.redb#Upstream.VSCodeProtocol",

				"Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocol/Policy.rs",

				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/browser/mainThread*.ts",
			],

			Outputs: &[
				"Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts",

				"Target/Knowledge.redb#DerivedMainThreadProtocol",
			],

			Renderer: "tsrs",

			Effect: "Emit the Cocoon MainThread wire, ownership, parameter-shape, shape-metadata and digest table from Rest protocol facts and authored policy when bytes differ",

			Gate: "CodegenCheck",

			Verb: "MainThreadProtocol",

			Renderers: &[
				"Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocol.rs",
			],

			Mechanism: Mechanism::Syntactic,

			Language: Language::TypeScript,
		},

		Generator {
			ID: "Maintain.Codegen.Protocol",

			Owner: "Maintain",

			Producer: "Maintain Codegen Protocol",

			Source: "Element/Maintain/CodegenProtocol/Source/Protocol/Fn.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.Protocol/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen Protocol",

			Policy: "Mixed",

			Certificate_Policy: "GateOnly",

			Status: "Registered",

			Model: "Rest protocol fact Target/Knowledge.redb#Upstream.VSCodeProtocol plus the typed CodegenProtocol::Protocol::Policy owner (provider overrides, excluded shapes, default provider/match/state and tile prefix); emits the ExtHostRPC handler, method, dispatch and gap rows shared by Mountain Generated/Surface/RPC.rs, Vine RPC.rs/Module.rs/Protocol.proto and the typed Derived::Protocol rows",

			Inputs: &[
				"Target/Knowledge.redb#Upstream.VSCodeProtocol",

				"Element/Maintain/CodegenProtocol/Source/Protocol/Policy.rs",

				"Element/Maintain/CodegenProtocol/Source/Protocol/Rpc.md",

				"Element/Maintain/CodegenProtocol/Source/Protocol/Vine.md",

				"Element/Maintain/CodegenProtocol/Source/Protocol/VineModule.md",

				"Element/Maintain/CodegenProtocol/Source/Protocol/VineProto.md",
			],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Surface/RPC.rs",

				"Element/Vine/Configuration/Generated/RPC.rs",

				"Element/Vine/Configuration/Generated/Module.rs",

				"Element/Vine/Configuration/Generated/Protocol.proto",

				"Target/Knowledge.redb#DerivedProtocol",
			],

			Renderer: "Quote",

			Effect: "Emit the Mountain and Vine RPC handler, method, dispatch and gap tables and the Vine proto from Rest protocol facts and the typed protocol policy when bytes differ, and publish the same rows as typed Derived::Protocol rows",

			Gate: "CodegenCheck",

			Verb: "Protocol",

			Renderers: &[
				"Element/Maintain/CodegenProtocol/Source/Protocol/Fn.rs",

				"Element/Maintain/CodegenProtocol/Source/Protocol/Render.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},

		Generator {
			ID: "Maintain.Codegen.LanguageFeatureSurface",

			Owner: "Maintain",

			Producer: "Maintain Codegen LanguageFeatureSurface",

			Source: "Element/Maintain/CodegenLanguageFeatureSurface/Source/LanguageFeatureSurface/Fn.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.LanguageFeatureSurface/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen LanguageFeatureSurface",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",

			Model: "Rest facts Target/Knowledge.redb#Upstream.VSCodeSchema and #Upstream.VSCodeProtocol, the Common ProviderType DTO enum and the typed CodegenLanguageFeatureSurface::LanguageFeatureSurface::Policy owner (variant -> schema field, provide method and prepare method tables); emits Mountain Generated/Surface/ILanguageFeaturesService.rs",

			Inputs: &[
				"Target/Knowledge.redb#Upstream.VSCodeSchema",

				"Target/Knowledge.redb#Upstream.VSCodeProtocol",

				"Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO/ProviderType.rs",

				"Element/Maintain/CodegenLanguageFeatureSurface/Source/LanguageFeatureSurface/Policy.rs",

				"Element/Maintain/CodegenLanguageFeatureSurface/Source/LanguageFeatureSurface/LanguageFeatureSurface.md",
			],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Surface/ILanguageFeaturesService.rs",
			],

			Renderer: "Quote",

			Effect: "Emit Mountain's ProviderType language-feature surface map from the upstream schema and protocol facts and the typed policy when bytes differ",

			Gate: "CodegenCheck",

			Verb: "LanguageFeatureSurface",

			Renderers: &[
				"Element/Maintain/CodegenLanguageFeatureSurface/Source/LanguageFeatureSurface/Fn.rs",

				"Element/Maintain/CodegenLanguageFeatureSurface/Source/LanguageFeatureSurface/Render.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},

		Generator {
			ID: "Maintain.Codegen.Endpoint",

			Owner: "Maintain",

			Producer: "Maintain Codegen Endpoint",

			Source: "Element/Maintain/CodegenEndpoint/Source/Endpoint.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.Endpoint/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen Endpoint",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",

			Model: "Common::Endpoint::Table::Rows validated by Common::Endpoint::Validate::Fn",

			Inputs: &[
				"Element/Common/Configuration/Source/Endpoint/Table.rs",

				"Element/Common/Configuration/Source/Endpoint/Row.rs",

				"Element/Common/Configuration/Source/Endpoint/Validate.rs",
			],

			Outputs: &[
				"Element/Common/Configuration/Source/Generated/Endpoint.rs",

				"Element/Common/TypeScript/Generated/Endpoint.ts",

				"Element/Common/TypeScript/Generated/Endpoint/Constants.ts",
			],

			Renderer: "Raw",

			Effect: "Emit the Rust and TypeScript fixed-endpoint constants from the Common endpoint table when their bytes differ",

			Gate: "CodegenCheck",

			Verb: "Endpoint",

			Renderers: &[
				"Element/Maintain/CodegenEndpoint/Source/Endpoint.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},

		Generator {
			ID: "Maintain.Codegen.SkyBridgeAdapters",

			Owner: "Maintain",

			Producer: "Maintain Codegen SkyBridgeAdapters",

			Source: "Element/Maintain/CodegenSkyBridgeAdapters/Source/SkyBridgeAdapters.rs",

			Version: "1.0.0",

			Schema: "Land.SkyBridgeAdapters/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen SkyBridgeAdapters",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",

			Model: "Rest vscode-protocol facts joined with typed Store::Derived MainThreadProtocol rows (Target/Knowledge.redb#DerivedMainThreadProtocol) and the authored SkyBridgeAdaptersPolicy manifest",

			Inputs: &[
				"Target/Knowledge.redb#Upstream.VSCodeProtocol",

				"Target/Knowledge.redb#DerivedMainThreadProtocol",

				"Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts",

				"Element/Maintain/Configuration/Codegen/SkyBridgeAdaptersPolicy.json",
			],

			Outputs: &[
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters.ts",

				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Shared.ts",

				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/MethodRows.ts",

				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Diagnostics.ts",

				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/SCM.ts",

				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/LanguageFeatures.ts",

				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Commands.ts",

				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Dialogs.ts",

				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Messages.ts",

				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Decorations.ts",

				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/EditorAndOutput.ts",

				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/EditorOperations.ts",

				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Debug.ts",

				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Testing.ts",

				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Task.ts",

				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Terminal.ts",

				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/WebView.ts",
			],

			Renderer: "tsrs",

			Effect: "Render the typed Sky bridge adapter modules (shared runtime, method rows, one module per family and the compatibility barrel; registration tables, DTO decoders, handle map and owner/origin guards) from facts, protocol rows and policy when bytes differ",

			Gate: "CodegenCheck",

			Verb: "SkyBridgeAdapters",

			Renderers: &[
				"Element/Maintain/CodegenSkyBridgeAdapters/Source/SkyBridgeAdapters.rs",
			],

			Mechanism: Mechanism::Syntactic,

			Language: Language::TypeScript,
		},

		Generator {
			ID: "Maintain.Codegen.DiagnosticRegistry",

			Owner: "Maintain",

			Producer: "Maintain Codegen DiagnosticRegistry",

			Source: "Element/Maintain/CodegenDiagnosticRegistry/Source/DiagnosticRegistry.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.DiagnosticRegistry/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen DiagnosticRegistry",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",

			Model: "Hosted::Diagnostic::CodeRegistry authored rows rendered to TypeScript",

			Inputs: &[
				"Substrate/Hosted/Source/Diagnostic/CodeRegistry.rs",

				"Substrate/Hosted/Source/Diagnostic/MessageCatalog.rs",

				"Substrate/Hosted/Source/ErrorTaxonomy.rs",
			],

			Outputs: &[
				"Element/Common/TypeScript/Function/DiagnosticRegistry.ts",

				"Element/Common/TypeScript/Function/DiagnosticRegistry/Constants.ts",
			],

			Renderer: "tsrs",

			Effect: "Emit the generated TypeScript diagnostic code registry and its compact constants module from the Hosted authored rows when bytes differ",

			Gate: "CodegenCheck",

			Verb: "DiagnosticRegistry",

			Renderers: &[
				"Element/Maintain/CodegenDiagnosticRegistry/Source/DiagnosticRegistry.rs",

				"Substrate/Hosted/Source/Diagnostic/CodeRegistry.rs",

				"Substrate/Hosted/Source/Diagnostic/MessageCatalog.rs",
			],

			Mechanism: Mechanism::Syntactic,

			Language: Language::TypeScript,
		},

		Generator {
			ID: "Maintain.Codegen.EnvironmentRegistry",

			Owner: "Maintain",

			Producer: "Maintain Codegen EnvironmentRegistry",

			Source: "Element/Maintain/CodegenEnvironmentRegistry/Source/EnvironmentRegistry.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.EnvironmentRegistry/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen EnvironmentRegistry",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",

			Model: "Hosted::Environment::Registry::Rows projected through Hosted::Environment::Render to typed Rust and TypeScript accessors",

			Inputs: &[
				"Substrate/Hosted/Source/Environment/Registry.rs",

				"Substrate/Hosted/Source/Environment/Render.rs",
			],

			Outputs: &[
				"Substrate/Hosted/Source/Environment/Typed.rs",

				"Element/Common/TypeScript/Generated/EnvironmentRegistry.ts",

				"Element/Common/TypeScript/Generated/EnvironmentRegistry",

				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Reader.ts",

				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Hosted.ts",

				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Store.ts",

				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Console.ts",

				"Element/Common/TypeScript/Generated/EnvironmentRegistry/OTel.ts",

				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Mist.ts",

				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Cache.ts",

				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Mountain.ts",

				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Maintain.ts",

				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Grove.ts",

				"Element/Common/TypeScript/Generated/EnvironmentRegistry/OS.ts",

				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Air.ts",

				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Node.ts",

				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Test.ts",

				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Cocoon.ts",

				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Wind.ts",

				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Rest.ts",
			],

			Renderer: "Raw",

			Effect: "Emit the typed Rust and TypeScript environment accessor projections from the Hosted registry when their bytes differ",

			Gate: "CodegenCheck",

			Verb: "EnvironmentRegistry",

			Renderers: &[
				"Element/Maintain/CodegenEnvironmentRegistry/Source/EnvironmentRegistry.rs",

				"Substrate/Hosted/Source/Environment/Render.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},

		Generator {
			ID: "Maintain.Codegen.URISchemeRegistry",

			Owner: "Maintain",

			Producer: "Maintain Codegen URISchemeRegistry",

			Source: "Element/Maintain/CodegenURISchemeRegistry/Source/URISchemeRegistry.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.URISchemeRegistry/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen URISchemeRegistry",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",

			Model: "Common::URI::Scheme::Table::Rows validated by Common::URI::Scheme::Validate::Table",

			Inputs: &[
				"Element/Common/Configuration/Source/URI/Scheme/Table.rs",

				"Element/Common/Configuration/Source/URI/Scheme/Row.rs",

				"Element/Common/Configuration/Source/URI/Scheme/Validate.rs",
			],

			Outputs: &[
				"Element/Common/Configuration/Source/Generated/URISchemeRegistry.rs",

				"Element/Common/TypeScript/Generated/URISchemeRegistry.ts",

				"Element/Common/TypeScript/Generated/URISchemeRegistry/Constants.ts",
			],

			Renderer: "Raw",

			Effect: "Emit the Rust and TypeScript URI-scheme registry projections from the Common scheme table when their bytes differ",

			Gate: "CodegenCheck",

			Verb: "URISchemeRegistry",

			Renderers: &[
				"Element/Maintain/CodegenURISchemeRegistry/Source/URISchemeRegistry.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},

		Generator {
			ID: "Maintain.Codegen.TerminalRegistry",

			Owner: "Maintain",

			Producer: "Maintain Codegen TerminalRegistry",

			Source: "Element/Maintain/CodegenTerminalRegistry/Source/TerminalRegistry.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.TerminalRegistry/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen TerminalRegistry",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",

			Model: "Common::Terminal::Table rows validated by Common::Terminal::Validate::Table",

			Inputs: &[
				"Element/Common/Configuration/Source/Terminal/Table.rs",

				"Element/Common/Configuration/Source/Terminal/Shell.rs",

				"Element/Common/Configuration/Source/Terminal/Profile.rs",

				"Element/Common/Configuration/Source/Terminal/DefaultStep.rs",

				"Element/Common/Configuration/Source/Terminal/Environment.rs",

				"Element/Common/Configuration/Source/Terminal/OSC.rs",

				"Element/Common/Configuration/Source/Terminal/PTY.rs",

				"Element/Common/Configuration/Source/Terminal/Persistence.rs",

				"Element/Common/Configuration/Source/Terminal/Validate.rs",
			],

			Outputs: &[
				"Element/Common/Configuration/Source/Generated/TerminalRegistry.rs",

				"Element/Common/TypeScript/Generated/TerminalRegistry.ts",

				"Element/Common/TypeScript/Generated/TerminalRegistry/Constants.ts",
			],

			Renderer: "Raw",

			Effect: "Emit the Rust and TypeScript terminal registry projections from the Common terminal table when their bytes differ",

			Gate: "CodegenCheck",

			Verb: "TerminalRegistry",

			Renderers: &[
				"Element/Maintain/CodegenTerminalRegistry/Source/TerminalRegistry.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},

		Generator {
			ID: "Maintain.Codegen.ValueConverters",

			Owner: "Maintain",

			Producer: "Maintain Codegen ValueConverters",

			Source: "Element/Maintain/CodegenValueConverters/Source/ValueConverters.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.ValueConverters/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen ValueConverters",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",

			Model: "Common::Value::Converter::Table rows validated against the derived Common DTO project and the pinned upstream TypeScript declarations",

			Inputs: &[
				"Element/Common/Configuration/Source/Value/Converter/Table.rs",

				"Element/Common/Configuration/Source/Value/Converter/Field.rs",

				"Element/Common/Configuration/Source/Value/Converter/Row.rs",

				"Element/Common/Configuration/Source/Value/Converter/Transform.rs",

				"Element/Common/Configuration/Source/Value/Converter/Kind.rs",

				"Element/Common/Configuration/Source/Value/Converter/Validate.rs",

				"Element/Maintain/DeriveDTO/Source/DTO/Manifest/Family.rs",

				"Element/Maintain/DeriveDTO/Source/DTO/Manifest",

				"Element/Common/Configuration/Source/Contract/Authentication/DTO.rs",

				"Element/Common/Configuration/Source/Contract/Chat/DTO.rs",

				"Element/Common/Configuration/Source/Contract/Comments/DTO.rs",

				"Element/Common/Configuration/Source/Contract/Configuration/DTO.rs",

				"Element/Common/Configuration/Source/Contract/Debug/DTO.rs",

				"Element/Common/Configuration/Source/Contract/Decoration/DTO.rs",

				"Element/Common/Configuration/Source/Contract/Diagnostic/DTO.rs",

				"Element/Common/Configuration/Source/Contract/Document/DTO.rs",

				"Element/Common/Configuration/Source/Runtime/DTO.rs",

				"Element/Common/Configuration/Source/Workbench/FileSystem/Contract/DTO.rs",

				"Element/Common/Configuration/Source/Workbench/IPC/DTO.rs",

				"Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO.rs",

				"Element/Common/Configuration/Source/Workbench/LanguageModel/DTO.rs",

				"Element/Common/Configuration/Source/Workbench/Localization/DTO.rs",

				"Element/Common/Configuration/Source/Workbench/Notebook/DTO.rs",

				"Element/Common/Configuration/Source/Workbench/Progress/DTO.rs",

				"Element/Common/Configuration/Source/Services/Project/SourceControlManagement/DTO.rs",

				"Element/Common/Configuration/Source/Services/Surface/StatusBar/DTO.rs",

				"Element/Common/Configuration/Source/Services/Project/Storage/DTO.rs",

				"Element/Common/Configuration/Source/Services/Project/Tasks/DTO.rs",

				"Element/Common/Configuration/Source/Services/Quality/Testing/DTO.rs",

				"Element/Common/Configuration/Source/Services/Surface/TreeView/DTO.rs",

				"Element/Common/Configuration/Source/Services/Surface/UserInterface/DTO.rs",

				"Element/Common/Configuration/Source/Services/Surface/Webview/DTO.rs",

				"Element/Common/Configuration/Source/Services/Surface/Window/DTO.rs",

				"Element/Common/Configuration/Source/Services/Project/Workspace/DTO.rs",

				"Element/Common/Configuration/Source/Contract/Authentication/DTO",

				"Element/Common/Configuration/Source/Contract/Chat/DTO",

				"Element/Common/Configuration/Source/Contract/Comments/DTO",

				"Element/Common/Configuration/Source/Contract/Configuration/DTO",

				"Element/Common/Configuration/Source/Contract/Debug/DTO",

				"Element/Common/Configuration/Source/Contract/Diagnostic/DTO",

				"Element/Common/Configuration/Source/Contract/Document/DTO",

				"Element/Common/Configuration/Source/Workbench/FileSystem/Contract/DTO",

				"Element/Common/Configuration/Source/Workbench/IPC/DTO",

				"Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO",

				"Element/Common/Configuration/Source/Workbench/LanguageModel/DTO",

				"Element/Common/Configuration/Source/Workbench/Localization/DTO",

				"Element/Common/Configuration/Source/Workbench/Notebook/DTO",

				"Element/Common/Configuration/Source/Workbench/Progress/DTO",

				"Element/Common/Configuration/Source/Services/Project/SourceControlManagement/DTO",

				"Element/Common/Configuration/Source/Services/Project/Storage/DTO",

				"Element/Common/Configuration/Source/Services/Project/Tasks/DTO",

				"Element/Common/Configuration/Source/Services/Quality/Testing/DTO",

				"Element/Common/Configuration/Source/Services/Surface/TreeView/DTO",

				"Element/Common/Configuration/Source/Services/Surface/UserInterface/DTO",

				"Element/Common/Configuration/Source/Services/Surface/Window/DTO",

				"Element/Common/Configuration/Source/Services/Project/Workspace/DTO",

				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/position.ts",

				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/range.ts",

				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/selection.ts",

				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/location.ts",

				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/textEdit.ts",

				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/diagnostic.ts",

				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/markdownString.ts",

				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/notebooks.ts",

				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/contrib/debug/common/debugProtocol.d.ts",
			],

			Outputs: &[
				"Element/Common/Configuration/Source/Generated/ValueConverters.rs",

				"Element/Common/TypeScript/Generated/ValueConverters.ts",

				"Element/Common/TypeScript/Generated/ValueConverters",

				"Element/Common/TypeScript/Generated/ValueConverters/Shared.ts",

				"Element/Common/TypeScript/Generated/ValueConverters/Position.ts",

				"Element/Common/TypeScript/Generated/ValueConverters/Range.ts",

				"Element/Common/TypeScript/Generated/ValueConverters/Selection.ts",

				"Element/Common/TypeScript/Generated/ValueConverters/Location.ts",

				"Element/Common/TypeScript/Generated/ValueConverters/TextEdit.ts",

				"Element/Common/TypeScript/Generated/ValueConverters/Diagnostic.ts",

				"Element/Common/TypeScript/Generated/ValueConverters/MarkdownString.ts",

				"Element/Common/TypeScript/Generated/ValueConverters/NotebookRange.ts",

				"Element/Common/TypeScript/Generated/ValueConverters/DebugThread.ts",

				"Element/Common/TypeScript/Generated/ValueConverters/DebugStackFrame.ts",
			],

			Renderer: "Raw",

			Effect: "Emit the Rust wire converters and TypeScript upstream value converters from the Common value-type conversion table when their bytes differ",

			Gate: "CodegenCheck",

			Verb: "ValueConverters",

			Renderers: &[
				"Element/Maintain/CodegenValueConverters/Source/ValueConverters.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},

		Generator {
			ID: "Maintain.Codegen.ObjectOwnership",

			Owner: "Maintain",

			Producer: "Maintain Codegen ObjectOwnership",

			Source: "Element/Maintain/CodegenObjectOwnership/Source/ObjectOwnership.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.ObjectOwnership/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen ObjectOwnership",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",

			Model: "Common::ObjectOwnership::Table::Rows validated by Common::ObjectOwnership::Validate::Table and rendered through Common::ObjectOwnership::Render",

			Inputs: &[
				"Element/Common/Configuration/Source/ObjectOwnership/Table.rs",

				"Element/Common/Configuration/Source/ObjectOwnership/Row.rs",

				"Element/Common/Configuration/Source/ObjectOwnership/Validate.rs",

				"Element/Common/Configuration/Source/ObjectOwnership/Render.rs",

				"Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Diagnostics/Markers.rs",

				"Element/Mountain/Configuration/Source/Environment/Interface/StatusBarProvider/EntryManagement/SetStatusBarEntryImpl.rs",

				"Element/Sky/Source/Function/Sky/Bridge/InstallStatusbar.ts",

				"Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts",

				"Element/Mountain/Test/App/FunctionalSmoke.mjs",

				"Element/Mountain/Configuration/Generated/Rest/Commands.rs",

				"Element/Mountain/Configuration/Generated/ContributionRegistry.rs",

				"Element/Mountain/Configuration/Source/Command/Registry.rs",

				"Element/Mountain/Configuration/Source/Command/Bootstrap/Registration/RegisterNativeCommands.rs",

				"Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/Webviews/WebviewState.rs",

				"Element/Mountain/Configuration/Source/Environment/Interface/WebviewProvider/Contract/ImplWebviewProvider.rs",

				"Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/Terminals.rs",

				"Element/Mountain/Configuration/Source/Environment/Runtime/TerminalProvider/Contract/ImplTerminalProvider.rs",

				"Element/Mountain/Configuration/Source/Environment/Runtime/TestProvider/Contract/ImplTesting.rs",

				"Element/Mountain/Configuration/Source/Environment/Runtime/TestProvider.rs",

				"Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Testing/TestingState.rs",

				"Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Features/ServiceState.rs",

				"Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/DebugState.rs",

				"Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/DebugState/RegisterDebugConfigurationProvider.rs",

				"Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState/ProviderRegistration.rs",

				"Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState/ProviderRegistration/RegisterProvider.rs",

				"Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/Registration/RegisterProvider.rs",
			],

			Outputs: &[
				"Element/Common/Configuration/Source/Generated/ObjectOwnership.rs",

				"Element/Common/TypeScript/Generated/ObjectOwnership.ts",
			],

			Renderer: "Raw",

			Effect: "Emit the Rust and TypeScript per-object ownership projections from the Common object-ownership table when their bytes differ",

			Gate: "CodegenCheck",

			Verb: "ObjectOwnership",

			Renderers: &[
				"Element/Maintain/CodegenObjectOwnership/Source/ObjectOwnership.rs",

				"Element/Maintain/CodegenObjectOwnership/Source/ObjectOwnership/Families.rs",

				"Element/Common/Configuration/Source/ObjectOwnership/Render.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},

		Generator {
			ID: "Maintain.Codegen.PathLayout",

			Owner: "Maintain",

			Producer: "Maintain Codegen PathLayout",

			Source: "Element/Maintain/CodegenPathLayout/Source/PathLayout.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.PathLayout/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen PathLayout",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",

			Model: "Common::Profile::Layout::Table::Rows::All validated by Common::Profile::Layout::Validate::Fn and rendered through Common::Profile::Layout::Project::Fn",

			Inputs: &[
				"Element/Common/Configuration/Source/Domain/Profile/Layout",
			],

			Outputs: &["Element/Common/TypeScript/Generated/PathLayout.ts"],

			Renderer: "Raw",

			Effect: "Emit the TypeScript path-layout projection from the Common path-layout table when its bytes differ",

			Gate: "CodegenCheck",

			Verb: "PathLayout",

			Renderers: &[
				"Element/Maintain/CodegenPathLayout/Source/PathLayout.rs",
			],

			Mechanism: Mechanism::Syntactic,

			Language: Language::TypeScript,
		},

		Generator {
			ID: "Maintain.Codegen.EnvironmentDescriptor",

			Owner: "Maintain",

			Producer: "Maintain Codegen EnvironmentDescriptor",

			Source: "Element/Maintain/CodegenEnvironmentDescriptor/Source/EnvironmentDescriptor.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.EnvironmentDescriptor/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen EnvironmentDescriptor",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",

			Model: "Common EnvironmentDescriptor::{Schema, Project} consumed through the declared Common dependency and rendered through Common Project::Fn over Common::Profile::Layout",

			Inputs: &[
				"Element/Common/Configuration/Source/Domain/EnvironmentDescriptor/Schema.rs",

				"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Utilities/Path/EnvironmentDescriptor/Resolve.rs",

				"Element/Common/Configuration/Source/Domain/EnvironmentDescriptor/Project.rs",

				"Element/Common/Configuration/Source/Domain/Profile/Layout/Storage/DefaultProfileID.rs",

				"Element/Common/Configuration/Source/Domain/Profile/Layout/Storage/DefaultProfileName.rs",

				"Element/Common/Configuration/Source/Domain/Profile/Layout/Storage/UserDir.rs",

				"Element/Common/Configuration/Source/Domain/Profile/Layout/Storage/ProfilesDir.rs",

				"Element/Common/Configuration/Source/Domain/Profile/Layout/Table/Resources.rs",

				"Element/Common/Configuration/Source/Domain/Profile/Layout/Resolve.rs",

				"Element/Common/Configuration/Source/Domain/Profile/Layout/Row.rs",
			],

			Outputs: &[
				"Element/Common/TypeScript/Generated/EnvironmentDescriptor.ts",
			],

			Renderer: "Raw",

			Effect: "Emit the TypeScript environment-descriptor projection from the Common environment-descriptor schema and Common path layout when its bytes differ",

			Gate: "CodegenCheck",

			Verb: "EnvironmentDescriptor",

			Renderers: &[
				"Element/Maintain/CodegenEnvironmentDescriptor/Source/EnvironmentDescriptor.rs",

				"Element/Common/Configuration/Source/Domain/EnvironmentDescriptor/Project.rs",
			],

			Mechanism: Mechanism::Syntactic,

			Language: Language::TypeScript,
		},

		Generator {
			ID: "Maintain.Codegen.Route",

			Owner: "Maintain",

			Producer: "Maintain Codegen Route",

			Source: "Element/Maintain/CodegenRoute/Source/Route.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.Route/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen Route",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",

			Model: "Common::Domain::Route::{Routes,Profiles,Overlays,Dimension} validated by Routes::Validate/Overlays::Validate/Dimension::Validate and RouteShell::Table::Validate, rendered through Common::Domain::Route::Project::{RoutePolicies,RouteCatalog,RoutePresets,Profiles,ProfileRoutes,Overlays,Dimension_TypeScript} and Common::Domain::RouteShell::Project::{ShellTable,ShellVariants}",

			Inputs: &[
				"Element/Common/Configuration/Source/Domain/Route",

				"Element/Common/Configuration/Source/Domain/RouteShell",
			],

			Outputs: &[
				"Element/Cocoon/Source/Configuration/Route/Value/RoutePolicies.ts",

				"Element/Sky/Source/Shell/RouteShell/Value/ShellTable.ts",

				"Element/Wind/Source/Configuration/Route/Dimension/ExtensionHostValue.ts",

				"Element/Wind/Source/Configuration/Route/Dimension/ShellValue.ts",

				"Element/Wind/Source/Configuration/Route/Dimension/TransportValue.ts",

				"Element/Wind/Source/Configuration/Route/Dimension/WorkbenchValue.ts",

				"Element/Wind/Source/Configuration/Route/Value/Overlays.ts",

				"Element/Wind/Source/Configuration/Route/Value/ProfileRoutes.ts",

				"Element/Wind/Source/Configuration/Route/Value/Profiles.ts",

				"Element/Wind/Source/Configuration/Route/Value/RoutePresets.ts",

				"Element/Wind/Source/Configuration/Route/Value/ShellVariants.ts",

				"Element/Wind/Source/Configuration/RouteCatalog/Value/RouteCatalog.ts",
			],

			Renderer: "Raw",

			Effect: "Emit the Cocoon route-policy table and Wind route catalog and presets from the Common route table when their bytes differ",

			Gate: "CodegenCheck",

			Verb: "Route",

			Renderers: &[
				"Element/Maintain/CodegenRoute/Source/Route.rs",

				"Element/Common/Configuration/Source/Domain/Route/Project.rs",

				"Element/Common/Configuration/Source/Domain/RouteShell/Project.rs",
			],

			Mechanism: Mechanism::Syntactic,

			Language: Language::TypeScript,
		},

		Generator {
			ID: "Maintain.Codegen.WindBridge",

			Owner: "Maintain",

			Producer: "Maintain Codegen WindBridge",

			Source: "Element/Maintain/CodegenWindBridge/Source/WindBridge.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.WindBridge/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen WindBridge",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",

			Model: "Common::Domain::WindBridge::{Tiles,Redirects} schema rows validated by Tiles::Validate/Redirects::Validate and rendered through the TypeScript Syntactic machine",

			Inputs: &[
				"Element/Common/Configuration/Source/Domain/WindBridge",
			],

			Outputs: &[
				"Element/Wind/Source/Registry/Tiles/Generated/WindTiles.ts",

				"Element/Wind/Source/Shim/Generated/ServiceRedirects.ts",
			],

			Renderer: "Raw",

			Effect: "Emit the Wind bridge tile rows and the swallowed-method redirect rows from the Common WindBridge schema when their bytes differ",

			Gate: "CodegenCheck",

			Verb: "WindBridge",

			Renderers: &[
				"Element/Maintain/CodegenWindBridge/Source/WindBridge.rs",

				"Element/Common/Configuration/Source/Domain/WindBridge/Tiles.rs",

				"Element/Common/Configuration/Source/Domain/WindBridge/Redirects.rs",
			],

			Mechanism: Mechanism::Syntactic,

			Language: Language::TypeScript,
		},

		Generator {
			ID: "Maintain.Codegen.Framework",

			Owner: "Maintain",

			Producer: "Maintain Codegen Framework",

			Source: "Element/Maintain/CodegenFramework/Source/Framework.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.Framework/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen Framework",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",

			Model: "Carrier::Ontology::Framework::Seed_Descriptors validated by Validate_Register and rendered through CodegenFramework::Framework::Render",

			Inputs: &[
				"Substrate/Carrier/Source/Ontology/Framework.rs",

				"Element/Maintain/CodegenFramework/Source",
			],

			Outputs: &["Documentation/GitHub/FrameworkRegister.md"],

			Renderer: "Raw",

			Effect: "Emit the human-readable framework register document from the Carrier framework descriptor rows when its bytes differ",

			Gate: "CodegenCheck",

			Verb: "Framework",

			Renderers: &[
				"Element/Maintain/CodegenFramework/Source/Framework.rs",
			],

			Mechanism: Mechanism::Report,

			Language: Language::Other,
		},

		Generator {
			ID: "Maintain.Codegen.Alembic",

			Owner: "Maintain",

			Producer: "Maintain Codegen Alembic",

			Source: "Element/Maintain/CodegenFramework/Source/AlembicRegister.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.Alembic/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen Alembic",

			Policy: "Mixed",

			Certificate_Policy: "GateOnly",

			Status: "Registered",

			Model: "Carrier::AlembicModel::Seed_Register validated by CodegenFramework::AlembicRegister::Validate_Register and rendered through CodegenFramework::AlembicRegister::{Render_Register,Render_TypeScript_Interface,Render_TypeScript_Function}; published as Store::Derived::Kind::{AlembicFlow,AlembicBenchmarkReport} rows",

			Inputs: &[
				"Substrate/Carrier/Source/AlembicModel.rs",

				"Element/Maintain/CodegenFramework/Source",
			],

			Outputs: &[
				"Documentation/GitHub/AlembicRegister.md",

				"Element/Common/TypeScript/Interface/Alembic.ts",

				"Element/Common/TypeScript/Function/Alembic.ts",

				"Target/Knowledge.redb#DerivedAlembicFlow",

				"Target/Knowledge.redb#DerivedAlembicBenchmarkReport",
			],

			Renderer: "Raw",

			Effect: "Emit the Alembic Register document and TypeScript mirror from the Carrier Alembic rows when their bytes differ and publish the derived alembic flow and benchmark report rows",

			Gate: "CodegenCheck",

			Verb: "Alembic",

			Renderers: &[
				"Element/Maintain/CodegenFramework/Source/AlembicRegister.rs",
			],

			Mechanism: Mechanism::Syntactic,

			Language: Language::TypeScript,
		},
	];

	ROWS
}

/// The canonical source directories of every registered generator, derived from
/// the `Source` parent directory of each `Generators()` row in committed order.
pub fn Generator_Source_Directories() -> Vec<&'static str> {

	let mut Out: Vec<&'static str> = Vec::new();

	for Row in Generators() {
		let Directory = match Row.Source.rsplit_once('/') {
			Some((Parent, _)) => Parent,

			None => Row.Source,
		};

		if !Directory.is_empty() && !Out.contains(&Directory) {
			Out.push(Directory);
		}
	}

	Out
}

/// The canonical source directories of every registered derivation and other
/// artifact, derived from the ledger `Source` parent directory in committed
/// order.
pub fn Derivation_Source_Directories() -> Vec<&'static str> {

	let mut Out: Vec<&'static str> = Vec::new();

	for Source in Derivations()
		.iter()
		.map(|Row| Row.Ledger.Source)
		.chain(Other_Artifacts().iter().map(|Row| Row.Ledger.Source))

	{
		let Directory = match Source.rsplit_once('/') {
			Some((Parent, _)) => Parent,

			None => Source,
		};

		if !Directory.is_empty() && !Out.contains(&Directory) {
			Out.push(Directory);
		}
	}

	Out
}

/// Finds the registered generator row owning one codegen verb spelling.
pub fn Find_Generator_By_Verb(
	Verb: &'static str,
) -> Option<&'static Generator> {

	Generators().iter().find(|Each| Each.Verb == Verb)
}

/// Every catalog derivation in `Catalog::All` order.
pub fn Derivations() -> &'static [Derivation] {

	static AUTHORED: &[Derivation] = &[
		Derivation {
			ID: "Maintain.FactKeys",

			Version: "1",

			Description: "Derived SCM and language-feature key tables plus certificate",

			Verb: "FactKeys",

			Section: Section::Artifacts,

			Artifact_Order: Some(1),

			Ledger: Ledger_Row {
				ID: "Maintain.Derive.FactKeys",

				Domain: "Maintain",

				Producer: "Maintain FactKeys",

				Source: "Element/Maintain/DeriveFactKeys/Source/FactKeys/Compute.rs",

				Version: "1.0.0",

				Schema: "Land.Certificate/1",

				Certificate: "Element/Mountain/Configuration/Generated/Fact/Keys.certificate.json",

				Inputs: &[
					"Target/Knowledge.redb#Upstream.VSCodeProtocol",

					"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/LanguageFeatures/Routing/Route.rs",
				],

				Outputs: &[
					"Element/Mountain/Configuration/Generated/Fact/Keys.rs",

					"Element/Mountain/Configuration/Generated/Fact/Keys.certificate.json",
				],

				Regen: "cargo run -q -p Maintain -- FactKeys",

				Policy: "CheckedIn",

				Certificate_Policy: "Canonical",

				Gate: "fact-keys",

				Renderers: &[
					"Element/Maintain/DeriveFactKeys/Source/FactKeys/Compute.rs",

					"Element/Maintain/DeriveFactKeys/Source/FactKeys/Render.rs",
				],

				Mechanism: Mechanism::Quote,

				Language: Language::Rust,
			},
		},

		Derivation {
			ID: "Maintain.KnowledgeDCE",

			Version: "knowledge-dce/5",

			Description: "Knowledge-driven per-profile/overlay DCE plan, certificate and dispatch helper",

			Verb: "KnowledgeDCE",

			Section: Section::Artifacts,

			Artifact_Order: Some(2),

			Ledger: Ledger_Row {
				ID: "Maintain.KnowledgeDCE",

				Domain: "Maintain",

				Producer: "Maintain KnowledgeDCE",

				Source: "Element/Maintain/Configuration/Source/KnowledgeDCE/Run.rs",

				Version: "5.0.0",

				Schema: "Land.Certificate/1",

				Certificate: ".config/land/generated/knowledge-dce/Certificate.json",

				Inputs: &[
					".config/land/generated/Profile_Descriptors.rs",

					".config/land/generated/profiles",

					"Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs",

					"Target/Knowledge.redb#Upstream.FactScan",

					"Element/Wind/Source/Configuration/Route/Value/Overlays.ts",

					"Element/Wind/Source/IPC/Channel.Table.ts",

					"Element/Wind/Source/IPC/ChannelRouteMap.ts",

					"Element/Wind/Source/Service/TauriMainProcessService/Tier/_IsMountainOwnedRoute.ts",

					"Element/Wind/Source/Shim/Type/ShimLevel.ts",

					"Element/Wind/Source/Utility/Tier.ts",
				],

				Outputs: &[
					".config/land/generated/knowledge-dce/Certificate.json",

					"Element/Wind/Source/Service/TauriMainProcessService/Tier/Generated/RouteDispatch.ts",

					"Target/Knowledge.redb#DerivedKnowledgeDCEPlan",

					"Target/Knowledge.redb#DerivedKnowledgeDCEState",
				],

				Regen: "cargo run -q -p Maintain -- KnowledgeDCE",

				Policy: "Mixed",

				Certificate_Policy: "Canonical",

				Gate: "knowledge-dce",

				Renderers: &[
					"Element/Maintain/Configuration/Source/KnowledgeDCE/Run.rs",

					"Element/Maintain/Configuration/Source/KnowledgeDCE/Render.rs",
				],

				Mechanism: Mechanism::Syntactic,

				Language: Language::TypeScript,
			},
		},

		Derivation {
			ID: "Maintain.ServiceGraph",

			Version: "1",

			Description: "Static workbench DI, service bag and Tauri state graph",

			Verb: "ServiceGraph",

			Section: Section::Artifacts,

			Artifact_Order: Some(10),

			Ledger: Ledger_Row {
				ID: "Maintain.ServiceGraph",

				Domain: "Maintain",

				Producer: "Maintain ServiceGraph",

				Source: "Element/Maintain/Configuration/Source/Derivation/ServiceGraph.rs",

				Version: "1",

				Schema: "Land.Certificate/1",

				Certificate: "",

				Inputs: &[
					"Dependency/Microsoft/Dependency/Editor/src",

					"Element/Sky/Source",

					"Element/Wind/Source",

					"Element/Mountain/Configuration/Source",

					"Target/Knowledge.redb#Contract.Service",

					"Target/Knowledge.redb#Projection.Consumer",

					"Element/Rest/Generated/Fact",
				],

				Outputs: &[],

				Regen: "cargo run -q -p Maintain -- ServiceGraph",

				Policy: "DirectiveOnly",

				Certificate_Policy: "DirectiveOnly",

				Gate: "service-graph",

				Renderers: &[
					"Element/Maintain/Configuration/Source/Derivation/ServiceGraph.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},

		Derivation {
			ID: "Maintain::FeatureMatrix",

			Version: "feature-matrix/2",

			Description: "Thin feature-gate x VS Code knowledge view over the canonical FeatureCore graph and certificate",

			Verb: "FeatureMatrix",

			Section: Section::Artifacts,

			Artifact_Order: Some(5),

			Ledger: Ledger_Row {
				ID: "Maintain.FeatureMatrix",

				Domain: "Maintain",

				Producer: "Maintain FeatureMatrix",

				Source: "Element/Maintain/Configuration/Source/FeatureMatrix/Derive.rs",

				Version: "feature-matrix/2",

				Schema: "Land.Certificate/1",

				Certificate: ".config/land/generated/feature-matrix/Certificate.json",

				Inputs: &[
					".config/land/profiles.toml",

					".config/land/generated/pairings.toml",

					".config/land/generated/Profile_Descriptors.rs",

					"Element/Mountain/Cargo.toml",

					".config/land/generated/profiles",

					"Element/Maintain/Configuration/Source/FeatureCore",

					"Element/Maintain/FeatureCore/Source",

					"Element/Maintain/Configuration/Source/FeatureMatrix",

					"Element/Maintain/FeatureMatrix/Source",

					"Element/Mountain/Configuration/Source",

					"Target/Knowledge.redb#Upstream.VSCodeAPI",
				],

				Outputs: &[
					".config/land/generated/feature-matrix/Certificate.json",
				],

				Regen: "cargo run -q -p Maintain -- FeatureMatrix",

				Policy: "CheckedIn",

				Certificate_Policy: "Canonical",

				Gate: "FeatureMatrixCheck",

				Renderers: &[
					"Element/Maintain/Configuration/Source/FeatureMatrix/Derive.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},

		Derivation {
			ID: "Maintain.FeatureCore",

			Version: "feature-core/4",

			Description: "Unified feature core and graph owner: canonical feature/capability registry, per-profile snapshots, FeatureGraph redb rows and generated runtime table/defines",

			Verb: "FeatureCore",

			Section: Section::Artifacts,

			Artifact_Order: Some(6),

			Ledger: Ledger_Row {
				ID: "Maintain.FeatureCore",

				Domain: "Maintain",

				Producer: "Maintain FeatureCore",

				Source: "Element/Maintain/Configuration/Source/FeatureCore/Derive.rs",

				Version: "feature-core/4",

				Schema: "Land.Certificate/1",

				Certificate: ".config/land/generated/feature-core/Certificate.json",

				Inputs: &[
					".config/land/profiles.toml",

					".config/land/generated/pairings.toml",

					".config/land/generated/Profile_Descriptors.rs",

					"Element/Mountain/Cargo.toml",

					"Element/Rest/Cargo.toml",

					"Element/Maintain/Cargo.toml",

					"Element/Air/Cargo.toml",

					".config/land/generated/profiles",

					"Element/Maintain/Configuration/Source/FeatureCore",

					"Element/Maintain/FeatureCore/Source",

					"Element/Maintain/DeriveTransport/Source",

					"Element/Common/Configuration/Source/Surface",

					"Element/Common/Configuration/Source/Surface.rs",

					"Element/Common/Configuration/Source/Provider",

					"Element/Common/Configuration/Source/ObjectOwnership",

					"Element/Common/Configuration/Source/Generated",

					"Target/Knowledge.redb#Upstream.EffectClaim",

					"Target/Knowledge.redb#Upstream.EffectClaimSnapshot",

					"Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts",
				],

				Outputs: &[
					".config/land/generated/feature-core/Certificate.json",

					"Element/Mountain/Configuration/Generated/FeatureCore/Manifest.rs",

					"Element/Sky/Source/Generated/FeatureCore/Defines.ts",

					"Element/Common/TypeScript/Generated/FeatureCore/Capability.ts",

					"Element/Common/TypeScript/Generated/FeatureCore/Runtime.ts",

					"Element/Mountain/Configuration/Generated/FeatureCore/ServicePlan.rs",

					"Element/Common/TypeScript/Generated/FeatureCore/ServicePlan.ts",

					"Element/Mountain/Configuration/Generated/FeatureCore/ProfileSurfaces.rs",

					"Element/Common/TypeScript/Generated/FeatureCore/ProfileSurfaces.ts",

					"Target/Knowledge.redb#DerivedFeatureGraph",
				],

				Regen: "cargo run -q -p Maintain -- FeatureCore",

				Policy: "Mixed",

				Certificate_Policy: "Canonical",

				Gate: "FeatureCoreCheck",

				Renderers: &[
					"Element/Maintain/Configuration/Source/FeatureCore/Derive.rs",

					"Element/Maintain/Configuration/Source/FeatureCore/Render.rs",

					"Element/Maintain/Configuration/Source/FeatureCore/ProfileSurfaces.rs",

					"Element/Maintain/Configuration/Source/FeatureCore/ServicePlan.rs",
				],

				Mechanism: Mechanism::Quote,

				Language: Language::Rust,
			},
		},

		Derivation {
			ID: "Maintain.FeatureConformance",

			Version: "feature-conformance/2",

			Description: "Feature x strategy x flavor conformance view over the canonical FeatureCore graph: 96 profiles across Legacy/Reactor x 8 flavors, omission policy, parity, behavior-loss baseline and fork gate",

			Verb: "FeatureConformance",

			Section: Section::Artifacts,

			Artifact_Order: Some(7),

			Ledger: Ledger_Row {
				ID: "Maintain.FeatureConformance",

				Domain: "Maintain",

				Producer: "Maintain FeatureConformance",

				Source: "Element/Maintain/Configuration/Source/FeatureConformance/Derive.rs",

				Version: "feature-conformance/2",

				Schema: "Land.Certificate/1",

				Certificate: ".config/land/generated/feature-conformance/Certificate.json",

				Inputs: &[
					".config/land/profiles.toml",

					".config/land/generated/pairings.toml",

					".config/land/generated/Profile_Descriptors.rs",

					"Element/Mountain/Cargo.toml",

					"Element/Rest/Cargo.toml",

					"Element/Maintain/Cargo.toml",

					"Element/Air/Cargo.toml",

					".config/land/generated/profiles",

					"Element/Maintain/Configuration/Source/FeatureCore",

					"Element/Maintain/FeatureCore/Source",

					"Element/Maintain/Configuration/Source/FeatureConformance",

					"Element/Maintain/Configuration/FeatureConformance/Baseline.rs",
				],

				Outputs: &[
					".config/land/generated/feature-conformance/Report.md",

					".config/land/generated/feature-conformance/Certificate.json",
				],

				Regen: "cargo run -q -p Maintain -- FeatureConformance",

				Policy: "CheckedIn",

				Certificate_Policy: "Canonical",

				Gate: "FeatureConformanceGate",

				Renderers: &[
					"Element/Maintain/Configuration/Source/FeatureConformance/Derive.rs",

					"Element/Maintain/Configuration/Source/FeatureConformance/Render.rs",
				],

				Mechanism: Mechanism::Report,

				Language: Language::Other,
			},
		},

		Derivation {
			ID: "Maintain.FeatureCoverage",

			Version: "feature-coverage/1",

			Description: "Automatic feature/capability taxonomy and per-profile coverage cells from upstream facts and typed policy/resolution rows",

			Verb: "FeatureCoverage",

			Section: Section::Artifacts,

			Artifact_Order: Some(8),

			Ledger: Ledger_Row {
				ID: "Maintain.FeatureCoverage",

				Domain: "Maintain",

				Producer: "Maintain FeatureCoverage",

				Source: "Element/Maintain/Configuration/Source/FeatureCoverage/Derive.rs",

				Version: "feature-coverage/1",

				Schema: "Land.Certificate/1",

				Certificate: ".config/land/generated/feature-coverage/Certificate.json",

				Inputs: &[
					"Element/Maintain/FeatureCoverage",

					"Element/Maintain/Configuration/Source/FeatureCoverage",

					"Element/Maintain/Configuration/Source/FeatureCoverage.rs",

					"Element/Rest/Configuration/Source/Fact/Upstream/FeatureArea",

					"Element/Common/Configuration/Source/Disable",

					"Element/Rest/Configuration/Source/Exclude",

					"Element/Maintain/Configuration/Source/FeatureCore",

					"Element/Maintain/FeatureCore/Source",

					"Target/Knowledge.redb#Upstream.FeatureArea",

					"Target/Knowledge.redb#DerivedFeatureArea",

					"Target/Knowledge.redb#DerivedFeatureCoverage",

					"Target/Knowledge.redb#DerivedSurface",

					"Target/Knowledge.redb#DerivedContainer",
				],

				Outputs: &[
					".config/land/generated/feature-coverage/Certificate.json",

					"Target/Knowledge.redb#DerivedFeatureArea",

					"Target/Knowledge.redb#DerivedFeatureCoverage",
				],

				Regen: "cargo run -q -p Maintain -- FeatureCoverage",

				Policy: "Mixed",

				Certificate_Policy: "Canonical",

				Gate: "FeatureCoverageCheck",

				Renderers: &[
					"Element/Maintain/Configuration/Source/FeatureCoverage/Derive.rs",

					"Element/Maintain/Configuration/Source/FeatureCoverage/Render.rs",

					"Element/Maintain/Configuration/Source/FeatureCoverage/Validate.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},

		Derivation {
			ID: "Store.Freeze.Platform",

			Version: "1",

			Description: "Platform flag freeze for the build target and resolved environment",

			Verb: "Derivations",

			Section: Section::Artifacts,

			Artifact_Order: Some(11),

			Ledger: Ledger_Row {
				ID: "Store.Freeze.Platform",

				Domain: "Store",

				Producer: "Store.Build.Freeze.Platform",

				Source: "Substrate/Store/Source/Build/Freeze/Platform/Derivation.rs",

				Version: "1",

				Schema: "Land.Certificate/1",

				Certificate: ".config/land/generated/platform-freeze/Certificate.json",

				Inputs: &[
					"Dependency/Microsoft/Dependency/Editor/src/vs/base/common/platform.ts",
				],

				Outputs: &[
					".config/land/generated/platform-freeze/Certificate.json",
				],

				Regen: "cargo run -q -p Maintain -- Derivations Emit --Only Store.Freeze.Platform",

				Policy: "BuildOnly",

				Certificate_Policy: "Canonical",

				Gate: "derivations",

				Renderers: &[
					"Substrate/Store/Source/Build/Freeze/Platform/Derivation.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},

		Derivation {
			ID: "tools.tauri-surface",

			Version: "2",

			Description: "Tauri command/ACL/CSP/MIME surface, aggregate default artifacts and per-profile least-privilege capability/permission/CSP projection",

			Verb: "Tools",

			Section: Section::Artifacts,

			Artifact_Order: Some(4),

			Ledger: Ledger_Row {
				ID: "Maintain.Tools.TauriSurface",

				Domain: "Maintain",

				Producer: "Maintain Tools TauriSurface",

				Source: "Element/Maintain/Configuration/Source/Tools/TauriSurface.rs",

				Version: "1.0.0",

				Schema: "Land.Certificate/1",

				Certificate: "Element/Mountain/Configuration/Generated/Tauri/Certificate.json",

				Inputs: &[
					"Element/Mountain/Configuration/TauriSecurity.json",

					"Element/Mountain/Configuration/Source/Binary/Main/Entry/Window/Build.rs",

					"Element/Mountain/tauri.conf.json",

					"Element/Mountain/Configuration/Source",

					"Element/Sky/Source",

					"Element/Wind/Source",

					"Element/Rest/Configuration/Source",

					"Element/Common/Configuration/Source",

					"Element/Cocoon/Source",

					"Substrate/Hosted/Source/MIME/FromExtension.rs",

					".config/land/profiles.toml",

					".config/land/generated/pairings.toml",

					".config/land/generated/Profile_Descriptors.rs",

					".config/land/generated/profiles",

					"Element/Mountain/Cargo.toml",

					"Element/Maintain/CodegenTier/Source/Output/Tier/CargoFeatures.rs",

					"Element/Maintain/CodegenTier/Source/Output/Tier/Table/Capabilities.rs",

					"Element/Mountain/Configuration/Generated/Transport/Manifest.rs",
				],

				Outputs: &[
					"Element/Mountain/Configuration/Generated/Tauri/Security.rs",

					"Element/Mountain/Configuration/Generated/Tauri/SecurityProfiles.rs",

					"Element/Mountain/Configuration/Generated/Tauri/Certificate.json",

					"Element/Mountain/permissions/default.toml",

					"Element/Mountain/permissions/profiles",

					"Element/Mountain/capabilities",
				],

				Regen: "cargo run -q -p Maintain -- Tools TauriSurface Generate",

				Policy: "CheckedIn",

				Certificate_Policy: "Canonical",

				Gate: "tauri-surface",

				Renderers: &[
					"Element/Maintain/Configuration/Source/Tools/TauriSurface.rs",
				],

				Mechanism: Mechanism::Quote,

				Language: Language::Rust,
			},
		},

		Derivation {
			ID: "tools.build-config",

			Version: "1",

			Description: "Build configuration validator rows",

			Verb: "Tools",

			Section: Section::Artifacts,

			Artifact_Order: Some(12),

			Ledger: Ledger_Row {
				ID: "tools.build-config",

				Domain: "Maintain",

				Producer: "Maintain Tools BuildConfig",

				Source: "Element/Maintain/Configuration/Source/Tools/Derive.rs",

				Version: "1",

				Schema: "Land.Certificate/1",

				Certificate: "",

				Inputs: &[
					".cargo/config.toml",

					"Cargo.toml",

					"Element/Mountain/tauri.conf.json",

					"Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/TauriConfigOverride.rs",

					"Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/Execute.rs",

					"Element/Mountain/Composition/Configuration/Source/Tauri/Configure_Tauri.rs",
				],

				Outputs: &[],

				Regen: "cargo run -q -p Maintain -- Tools BuildConfig",

				Policy: "DirectiveOnly",

				Certificate_Policy: "DirectiveOnly",

				Gate: "build-config",

				Renderers: &[
					"Element/Maintain/Configuration/Source/Tools/Derive.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},

		Derivation {
			ID: "tools.nls",

			Version: "2",

			Description: "Localization validation rows and typed NLS package-bundle/locale projections (Rust and TypeScript)",

			Verb: "Tools",

			Section: Section::Artifacts,

			Artifact_Order: Some(13),

			Ledger: Ledger_Row {
				ID: "tools.nls",

				Domain: "Maintain",

				Producer: "Maintain Tools NLS",

				Source: "Element/Maintain/Configuration/Source/Tools/Derive.rs",

				Version: "2",

				Schema: "Land.Certificate/1",

				Certificate: "",

				Inputs: &[
					"Element/Rest/Target/Bundle",

					"Dependency/Microsoft/Dependency/Editor/build/lib/i18n.ts",

					"Dependency/Microsoft/Dependency/Editor/extensions/*/package.nls*.json",

					"Element/Maintain/ToolsCore/Source/NLS.rs",

					"Element/Maintain/ToolsCore/Source/NLS/Projection.rs",

					"Element/Maintain/Configuration/Source/Tools/Derive.rs",

					"Element/Common/Configuration/Source/Workbench/Localization/LocaleLabels.rs",
				],

				Outputs: &[
					"Element/Common/Configuration/Source/Generated/NLS/PackageBundles.rs",

					"Element/Common/Configuration/Source/Generated/NLS/Locales.rs",

					"Element/Sky/Source/Generated/NLS/PackageBundles.ts",

					"Element/Sky/Source/Generated/NLS/Locales.ts",
				],

				Regen: "cargo run -q -p Maintain -- Derivations Emit --Only tools.nls",

				Policy: "CheckedIn",

				Certificate_Policy: "GateOnly",

				Gate: "nls",

				Renderers: &[
					"Element/Maintain/Configuration/Source/Tools/Derive.rs",

					"Element/Maintain/ToolsCore/Source/NLS/Projection.rs",
				],

				Mechanism: Mechanism::Quote,

				Language: Language::Rust,
			},
		},

		Derivation {
			ID: "Maintain.Provenance",

			Version: "1",

			Description: "Generated-artifact provenance manifest: versions, schemas, regeneration commands and content digests",

			Verb: "Provenance",

			Section: Section::Artifacts,

			Artifact_Order: Some(14),

			Ledger: Ledger_Row {
				ID: "Maintain.Provenance",

				Domain: "Maintain",

				Producer: "Maintain Provenance",

				Source: "Element/Maintain/Configuration/Source/Provenance/Domain.rs",

				Version: "1",

				Schema: "Land.Provenance/1",

				Certificate: "",

				Inputs: &[
					"Element/Maintain/Configuration/Source/Registry.rs",

					"Element/Maintain/Configuration/Source/Registry",

					"Element/Maintain/Configuration/Source/Provenance",

					"Element/Maintain/GeneratorRegistry/Source/Library.rs",

					"Element/Maintain/Generator/Source/Provenance",
				],

				Outputs: &["Target/Knowledge.redb#DerivedProvenanceLedger"],

				Regen: "cargo run -q -p Maintain -- Provenance",

				Policy: "BuildOnly",

				Certificate_Policy: "GateOnly",

				Gate: "provenance",

				Renderers: &[
					"Element/Maintain/Configuration/Source/Provenance/Domain.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},

		Derivation {
			ID: "Maintain.RestFacts",

			Version: "1",

			Description: "Rest fact snapshot derivation with freshness and auto-regeneration prelude",

			Verb: "Facts",

			Section: Section::Artifacts,

			Artifact_Order: Some(15),

			Ledger: Ledger_Row {
				ID: "Maintain.RestFacts",

				Domain: "Maintain",

				Producer: "Maintain.RestFacts",

				Source: "Element/Maintain/Configuration/Source/Derivation/RestFacts.rs",

				Version: "1",

				Schema: "Land.Certificate/1",

				Certificate: "",

				Inputs: &["Target/Knowledge.redb#Upstream.FactSnapshot"],

				Outputs: &[],

				Regen: "cargo build -p Rest --bin Rest; then run `Maintain Facts` (or `Rest.exe Fact` with working directory Element/Rest)",

				Policy: "DirectiveOnly",

				Certificate_Policy: "DirectiveOnly",

				Gate: "facts",

				Renderers: &[
					"Element/Maintain/Configuration/Source/Derivation/RestFacts.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},

		Derivation {
			ID: "Maintain.ContributionGraph",

			Version: "contribution-graph/1",

			Description: "VS Code contribution graph with profile/feature liveness and generated tables",

			Verb: "ContributionGraph",

			Section: Section::Artifacts,

			Artifact_Order: Some(9),

			Ledger: Ledger_Row {
				ID: "Maintain.ContributionGraph",

				Domain: "Maintain",

				Producer: "Maintain ContributionGraph",

				Source: "Element/Maintain/Configuration/Source/ContributionGraph/Derive.rs",

				Version: "contribution-graph/1",

				Schema: "Land.Certificate/1",

				Certificate: ".config/land/generated/contribution-graph/Certificate.json",

				Inputs: &[
					"Target/Knowledge.redb#Contract.Command",

					"Target/Knowledge.redb#Inventory.Menu",

					"Target/Knowledge.redb#Inventory.Keybinding",

					"Target/Knowledge.redb#Interface.ExtensionPoint",

					"Target/Knowledge.redb#Upstream.Contribution",
				],

				Outputs: &[
					"Element/Maintain/Configuration/Generated/ContributionGraph.rs",

					"Element/Maintain/Configuration/Generated/ContributionGraph.ts",

					"Element/Maintain/Configuration/Generated/ContributionGraphLiveness.ts",

					"Element/Rest/Configuration/Generated/ContributionLiveness.rs",

					".config/land/generated/contribution-graph/Certificate.json",

					"Target/Knowledge.redb#DerivedContributionGraphReport",
				],

				Regen: "cargo run -q -p Maintain -- ContributionGraph Emit",

				Policy: "Mixed",

				Certificate_Policy: "Canonical",

				Gate: "ContributionGraphCheck",

				Renderers: &[
					"Element/Maintain/Configuration/Source/ContributionGraph/Derive.rs",

					"Element/Maintain/Configuration/Source/ContributionGraph/Render.rs",

					"Element/Maintain/Configuration/Source/ContributionGraph/DCE/Render.rs",
				],

				Mechanism: Mechanism::Quote,

				Language: Language::Rust,
			},
		},

		Derivation {
			ID: "Maintain.Conformance",

			Version: "conformance/2",

			Description: "Canonical provenance certificate for the recorded Reactor conformance rows",

			Verb: "Derivations",

			Section: Section::Artifacts,

			Artifact_Order: Some(16),

			Ledger: Ledger_Row {
				ID: "Maintain.Conformance",

				Domain: "Maintain",

				Producer: "Maintain Conformance",

				Source: "Element/Maintain/Configuration/Source/Derivation/Conformance.rs",

				Version: "conformance/2",

				Schema: "Land.Certificate/1",

				Certificate: "Element/Mountain/Configuration/Source/IPC/ReactorConformance/Generated/Certificates.certificate.json",

				Inputs: &[
					"Element/Mountain/Configuration/Source/IPC/ReactorConformance/*.rs",

					"Element/Mountain/Configuration/Source/IPC/ReactorConformance/*/*.rs",

					"Substrate/Reactor/Source/Conformance.rs",

					"Substrate/Reactor/Source/Conformance/*.rs",

					"Target/Knowledge.redb#DerivedReactorConformanceCertificate",
				],

				Outputs: &[
					"Element/Mountain/Configuration/Source/IPC/ReactorConformance/Generated/Certificates.certificate.json",
				],

				Regen: "cargo run -q -p Maintain -- Derivations Emit --Only Maintain.Conformance",

				Policy: "CheckedIn",

				Certificate_Policy: "Canonical",

				Gate: "ConformanceGate",

				Renderers: &[
					"Element/Maintain/Configuration/Source/Derivation/Conformance.rs",
				],

				Mechanism: Mechanism::Report,

				Language: Language::Other,
			},
		},

		Derivation {
			ID: "Maintain.LanguageAssociations",

			Version: "language-associations/1",

			Description: "Derived VS Code language-association tables, aliases and built-in language ids",

			Verb: "LanguageAssociations",

			Section: Section::Artifacts,

			Artifact_Order: Some(17),

			Ledger: Ledger_Row {
				ID: "Maintain.LanguageAssociations",

				Domain: "Maintain",

				Producer: "Maintain LanguageAssociations",

				Source: "Element/Maintain/Configuration/Source/LanguageAssociations/Derive.rs",

				Version: "language-associations/1",

				Schema: "Land.Certificate/1",

				Certificate: "Element/Mountain/Configuration/Generated/Fact/LanguageAssociations.certificate.json",

				Inputs: &[
					"Target/Knowledge.redb#Upstream.Contribution",

					"Element/Mountain/Configuration/LanguageAssociations.json",
				],

				Outputs: &[
					"Element/Mountain/Configuration/Generated/Fact/LanguageAssociations.rs",

					"Element/Mountain/Configuration/Generated/Fact/LanguageAssociations.certificate.json",

					"Element/Air/Configuration/Generated/ContributionLanguage.rs",
				],

				Regen: "cargo run -q -p Maintain -- LanguageAssociations",

				Policy: "CheckedIn",

				Certificate_Policy: "Canonical",

				Gate: "LanguageAssociationsGate",

				Renderers: &[
					"Element/Maintain/Configuration/Source/LanguageAssociations/Derive.rs",

					"Element/Maintain/Configuration/Source/LanguageAssociations/Render.rs",
				],

				Mechanism: Mechanism::Quote,

				Language: Language::Rust,
			},
		},

		Derivation {
			ID: "Maintain.AssetTables",

			Version: "asset-tables/2",

			Description: "Derived static asset MIME rows with cache/request policy flags and localized built-in theme tables",

			Verb: "AssetTables",

			Section: Section::Artifacts,

			Artifact_Order: Some(18),

			Ledger: Ledger_Row {
				ID: "Maintain.AssetTables",

				Domain: "Maintain",

				Producer: "Maintain AssetTables",

				Source: "Element/Maintain/Configuration/Source/AssetTables/Derive.rs",

				Version: "asset-tables/2",

				Schema: "Land.Certificate/1",

				Certificate: "Element/Mountain/Configuration/Generated/Asset/Tables.certificate.json",

				Inputs: &[
					"Substrate/Hosted/Source/MIME/FromExtension.rs",

					"Target/Knowledge.redb#Upstream.Contribution",

					"Dependency/Microsoft/Dependency/Editor/extensions/theme-abyss/package.nls.json",

					"Dependency/Microsoft/Dependency/Editor/extensions/theme-defaults/package.nls.json",

					"Dependency/Microsoft/Dependency/Editor/extensions/theme-kimbie-dark/package.nls.json",

					"Dependency/Microsoft/Dependency/Editor/extensions/theme-modern-icons/package.nls.json",

					"Dependency/Microsoft/Dependency/Editor/extensions/theme-monokai-dimmed/package.nls.json",

					"Dependency/Microsoft/Dependency/Editor/extensions/theme-monokai/package.nls.json",

					"Dependency/Microsoft/Dependency/Editor/extensions/theme-quietlight/package.nls.json",

					"Dependency/Microsoft/Dependency/Editor/extensions/theme-red/package.nls.json",

					"Dependency/Microsoft/Dependency/Editor/extensions/theme-seti/package.nls.json",

					"Dependency/Microsoft/Dependency/Editor/extensions/theme-solarized-dark/package.nls.json",

					"Dependency/Microsoft/Dependency/Editor/extensions/theme-solarized-light/package.nls.json",

					"Dependency/Microsoft/Dependency/Editor/extensions/theme-tomorrow-night-blue/package.nls.json",
				],

				Outputs: &[
					"Element/Mountain/Configuration/Generated/Asset/Tables.rs",

					"Element/Sky/Source/Generated/Asset/Themes.ts",

					"Element/Mountain/Configuration/Generated/Asset/Tables.certificate.json",
				],

				Regen: "cargo run -q -p Maintain -- AssetTables",

				Policy: "CheckedIn",

				Certificate_Policy: "Canonical",

				Gate: "AssetTablesGate",

				Renderers: &[
					"Element/Maintain/Configuration/Source/AssetTables/Derive.rs",

					"Element/Maintain/Configuration/Source/AssetTables/Render.rs",
				],

				Mechanism: Mechanism::Quote,

				Language: Language::Rust,
			},
		},

		Derivation {
			ID: "Maintain.Codegen.DTO",

			Version: "dto/8",

			Description: "Common DTO Sky declarations and Mountain aliases derived from Rust DTO sources, plus the folded cross-language contract codecs (shared module, compact codec runtime module, one module per contract family and compatibility barrel) and DTO certificate",

			Verb: "Codegen",

			Section: Section::Generators,

			Artifact_Order: None,

			Ledger: Empty_Ledger,
		},

		Derivation {
			ID: "Maintain.Functionality",

			Version: "functionality/1",

			Description: "Canonical FunctionalityRegistry rows, typed Rust/TypeScript projections and Store::Derived publication",

			Verb: "Derivations",

			Section: Section::Generators,

			Artifact_Order: None,

			Ledger: Empty_Ledger,
		},

		Derivation {
			ID: "Maintain.GroveAPIBridge",

			Version: "grove-api-bridge/1",

			Description: "Grove built-in API method rows derived from upstream vscode.d.ts surface facts and typed APIBridge policy rows",

			Verb: "Derivations",

			Section: Section::Generators,

			Artifact_Order: None,

			Ledger: Empty_Ledger,
		},

		Derivation {
			ID: "Maintain.ReactorDescriptors",

			Version: "2",

			Description: "Derive and validate ReactorCommands/ReactorDomainCommands descriptor metadata from Common channel, Store vocabulary and authored row policy and prove the ReactorSchema routing projection consumes canonical SurfaceDescriptor rows",

			Verb: "Gate",

			Section: Section::Artifacts,

			Artifact_Order: Some(20),

			Ledger: Ledger_Row {
				ID: "Maintain.ReactorDescriptors",

				Domain: "Maintain",

				Producer: "Maintain ReactorDescriptors",

				Source: "Element/Maintain/Configuration/Source/Derivation/ReactorDescriptors.rs",

				Version: "2",

				Schema: "Land.Certificate/1",

				Certificate: "",

				Inputs: &[
					"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",

					"Element/Common/Configuration/Source/Workbench/IPC/Channel/Priority/Priority.rs",

					"Substrate/Store/Source/Foundation/Vocabulary.rs",

					"Element/Mountain/Configuration/Source/IPC/CommandDescriptor/FileRows.rs",

					"Element/Mountain/Configuration/Source/IPC/CommandDescriptor/DomainRows.rs",

					"Element/Mountain/Configuration/Source/IPC/ReactorSchema/Canonical.rs",

					"Element/Mountain/Configuration/Source/IPC/ReactorSchema/Projection.rs",

					"Element/Mountain/Configuration/Source/IPC/ReactorSchema/VSCodeDts.rs",

					"Element/Mountain/Configuration/Source/IPC/ReactorSchema/VSCodeAPI.rs",

					"Element/Mountain/Configuration/Source/IPC/ReactorSchema/EffectClaim.rs",

					"Element/Mountain/Configuration/Source/IPC/ReactorSchema/Reverse.rs",
				],

				Outputs: &[],

				Regen: "cargo run -q -p Maintain -- Gate",

				Policy: "DirectiveOnly",

				Certificate_Policy: "DirectiveOnly",

				Gate: "ReactorDescriptorsCheck",

				Renderers: &[
					"Element/Maintain/Configuration/Source/Derivation/ReactorDescriptors.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},

		Derivation {
			ID: "Maintain.CommandWire",

			Version: "command-wire/1",

			Description: "Typed Rust command-wire enums, row tables and wire() dispatch derived from Reactor descriptor rows and typed command enum declarations",

			Verb: "CommandWire",

			Section: Section::Artifacts,

			Artifact_Order: Some(19),

			Ledger: Ledger_Row {
				ID: "Maintain.CommandWire",

				Domain: "Maintain",

				Producer: "Maintain CommandWire",

				Source: "Element/Maintain/Configuration/Source/CommandWire/Derive.rs",

				Version: "command-wire/1",

				Schema: "Land.Certificate/1",

				Certificate: "Element/Mountain/Configuration/Generated/IPC/CommandWire.certificate.json",

				Inputs: &[
					"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",

					"Element/Common/Configuration/Source/Workbench/IPC/Channel/Priority/Priority.rs",

					"Element/Mountain/Configuration/Source/IPC/CommandRuntime/Command/File.rs",

					"Element/Mountain/Configuration/Source/IPC/CommandDescriptor/FileRows.rs",

					"Element/Mountain/Configuration/Source/IPC/CommandRuntime/Command/Domain.rs",

					"Element/Mountain/Configuration/Source/IPC/CommandDescriptor/DomainRows.rs",

					"Substrate/Store/Source/Foundation/Vocabulary.rs",
				],

				Outputs: &[
					"Element/Mountain/Configuration/Generated/IPC/CommandWire.rs",

					"Element/Mountain/Configuration/Generated/IPC/CommandWire.certificate.json",
				],

				Regen: "cargo run -q -p Maintain -- CommandWire",

				Policy: "CheckedIn",

				Certificate_Policy: "Canonical",

				Gate: "CommandWireCheck",

				Renderers: &[
					"Element/Maintain/Configuration/Source/CommandWire/Derive.rs",

					"Element/Maintain/Configuration/Source/CommandWire/Render.rs",
				],

				Mechanism: Mechanism::Quote,

				Language: Language::Rust,
			},
		},

		Derivation {
			ID: "Maintain.TestBuildContract",

			Version: "test-build-contract/1",

			Description: "Static upstream test-build contract (harness assets, test pins, applicability overlay, defaults) and its build-only provenance certificate",

			Verb: "Derivations",

			Section: Section::Artifacts,

			Artifact_Order: Some(21),

			Ledger: Ledger_Row {
				ID: "Maintain.TestBuildContract",

				Domain: "Maintain",

				Producer: "Maintain TestBuildContract",

				Source: "Element/Maintain/Configuration/Source/Derivation/TestBuild.rs",

				Version: "test-build-contract/1",

				Schema: "Land.Certificate/1",

				Certificate: "",

				Inputs: &[
					"Element/Rest/Configuration/Source/Test/Stage/Harness.rs",

					"Element/Rest/Configuration/Source/Test/Gate/Roots.rs",

					"Element/Maintain/Configuration/Source/Build/Driver/CLI/Environment/Test_Build.rs",

					"package.json",

					"Element/Rest/Test/Upstream/Applicability/land.json",

					"Element/Sky/Source/Workbench/TestHarness",

					"Element/Rest/Test/Upstream/Run.mjs",

					"Element/Rest/Test/Upstream/Build.ps1",

					"Element/Rest/Test/Upstream/ElectronOracle.mjs",

					"Element/Mountain/Test/Run.ps1",

					"Element/Mountain/Test/App/TauriIPCTransport.test.mjs",

					"Element/Rest/Configuration/Test/Program.json",

					"Element/Rest/Configuration/Source/Test/Build/Program.rs",

					"Element/Mountain/Configuration/Test/Program.json",

					"Element/Cocoon/Configuration/Test/Program.json",
				],

				Outputs: &[
					"Target/land-test/TestBuildContract.certificate.json",
				],

				Regen: "cargo run -q -p Maintain -- Derivations Emit --Only Maintain.TestBuildContract",

				Policy: "BuildOnly",

				Certificate_Policy: "GateOnly",

				Gate: "TestBuildContractCheck",

				Renderers: &[
					"Element/Maintain/Configuration/Source/Derivation/TestBuild.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},

		Derivation {
			ID: "Maintain.DecisionPolicy",

			Version: "decision-policy/3",

			Description: "Generated decision policy: operation-class timeout/retry decisions with provenance",

			Verb: "DecisionPolicy",

			Section: Section::Artifacts,

			Artifact_Order: Some(22),

			Ledger: Ledger_Row {
				ID: "Maintain.DecisionPolicy",

				Domain: "Maintain",

				Producer: "Maintain DecisionPolicy",

				Source: "Element/Maintain/DecisionPolicy/Source/Derive.rs",

				Version: "decision-policy/3",

				Schema: "Land.DecisionPolicy/1",

				Certificate: "",

				Inputs: &[
					"Element/Maintain/DecisionPolicy/Source",

					"Substrate/Hosted/Source/Backoff/Policy.rs",
				],

				Outputs: &[
					"Element/Common/TypeScript/Generated/DecisionPolicy/DecisionPolicy.ts",

					"Element/Mountain/Configuration/Generated/DecisionPolicy/DecisionPolicy.rs",

					"Target/Knowledge.redb#DerivedDecisionPolicy",
				],

				Regen: "cargo run -q -p Maintain -- DecisionPolicy",

				Policy: "Mixed",

				Certificate_Policy: "GateOnly",

				Gate: "DecisionPolicyCheck",

				Renderers: &[
					"Element/Maintain/DecisionPolicy/Source/Derive.rs",

					"Element/Maintain/DecisionPolicy/Source/Render.rs",
				],

				Mechanism: Mechanism::Quote,

				Language: Language::Rust,
			},
		},

		Derivation {
			ID: "Maintain.StateAuthority",

			Version: "state-authority/1",

			Description: "Generated single-authority state matrix: per-domain owner, upstream service fact, Sky projection/gate and mirror verdict",

			Verb: "StateAuthority",

			Section: Section::Artifacts,

			Artifact_Order: Some(23),

			Ledger: Ledger_Row {
				ID: "Maintain.StateAuthority",

				Domain: "Maintain",

				Producer: "Maintain StateAuthority",

				Source: "Element/Maintain/StateAuthority/Source/Library.rs",

				Version: "state-authority/1",

				Schema: "Land.StateAuthority/1",

				Certificate: "",

				Inputs: &[
					"Element/Maintain/CodegenServices/Source/Services/Record/Manifest.rs",

					"Target/Knowledge.redb#DerivedMainThreadProtocol",

					"Element/Sky/Source/Function/Sky/Bridge",

					"Element/Sky/Source/Function/Sky/Bridge/Function/InstallSkyBridge.ts",

					"Element/Wind/Source/IPC/SkyEvent.ts",

					"Element/Maintain/Configuration/Codegen/SkyBridgeAdaptersPolicy.json",
				],

				Outputs: &[
					"Element/Common/TypeScript/Generated/StateAuthority/StateAuthority.ts",

					"Target/Knowledge.redb#DerivedStateAuthority",
				],

				Regen: "cargo run -q -p Maintain -- StateAuthority",

				Policy: "Mixed",

				Certificate_Policy: "GateOnly",

				Gate: "StateAuthorityCheck",

				Renderers: &[
					"Element/Maintain/StateAuthority/Source/Library.rs",
				],

				Mechanism: Mechanism::Syntactic,

				Language: Language::TypeScript,
			},
		},

		Derivation {
			ID: "Maintain.Ownership",

			Version: "ownership/1",

			Description: "Generated artifact ownership map: producer, owned outputs, declared consumers and drift findings",

			Verb: "Ownership",

			Section: Section::Artifacts,

			Artifact_Order: Some(24),

			Ledger: Ledger_Row {
				ID: "Maintain.Ownership",

				Domain: "Maintain",

				Producer: "Maintain Ownership",

				Source: "Element/Maintain/Configuration/Source/Ownership.rs",

				Version: "ownership/1",

				Schema: "Land.Ownership/1",

				Certificate: "",

				Inputs: &[
					"Element/Maintain/Configuration/Source/Registry.rs",

					"Element/Maintain/Configuration/Source/Registry",

					"Element/Maintain/Configuration/Source/Validate/Check/JSON_Boundary.rs",

					"Element/Maintain/Configuration/Source/Ownership.rs",

					"Element/*/Configuration/Generated",

					"Element/*/Source/Generated",

					".config/land/generated",
				],

				Outputs: &[".config/land/generated/ownership/Ownership.toml"],

				Regen: "cargo run -q -p Maintain -- Ownership",

				Policy: "CheckedIn",

				Certificate_Policy: "GateOnly",

				Gate: "ownership",

				Renderers: &[
					"Element/Maintain/Configuration/Source/Ownership.rs",

					"Element/Maintain/Configuration/Source/Ownership/Render.rs",

					"Element/Maintain/Configuration/Source/Ownership/Size/Render.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},

		Derivation {
			ID: "Maintain.WorkspaceTopology",

			Version: "workspace-topology/1",

			Description: "Typed workspace topology audit and owned manifest projection: npm packages, internal exports/dependencies, tsconfig paths, source aliases, Cargo members/dependencies and crate edges",

			Verb: "WorkspaceTopology",

			Section: Section::Artifacts,

			Artifact_Order: Some(25),

			Ledger: Ledger_Row {
				ID: "Maintain.WorkspaceTopology",

				Domain: "Maintain",

				Producer: "Maintain WorkspaceTopology",

				Source: "Element/Maintain/WorkspaceTopology/Source/Library.rs",

				Version: "workspace-topology/1",

				Schema: "Land.WorkspaceTopology/1",

				Certificate: "",

				Inputs: &[
					"Element/Maintain/WorkspaceTopology/Source",

					"package.json",

					"Element/Common/package.json",

					"Element/Wind/package.json",

					"Element/Sky/package.json",

					"Element/Cocoon/package.json",

					"Element/Rest/package.json",

					"Element/Worker/package.json",

					"Element/Echo/package.json",

					"Element/Common/tsconfig.base.json",

					"Element/Common/tsconfig.json",

					"Element/Sky/tsconfig.json",

					"Element/Wind/tsconfig.json",

					"Element/Cocoon/tsconfig.json",

					"Element/Echo/tsconfig.base.json",

					"Element/Worker/tsconfig.base.json",

					"Element/Cocoon/vitest.config.ts",

					"Element/Sky/vitest.config.ts",

					"Element/Wind/vitest.config.ts",

					"Element/Sky/astro.config.ts",

					"Cargo.toml",

					"Element/*/Cargo.toml",

					"Substrate/*/Cargo.toml",
				],

				Outputs: &[],

				Regen: "cargo run -q -p Maintain -- WorkspaceTopology",

				Policy: "DirectiveOnly",

				Certificate_Policy: "DirectiveOnly",

				Gate: "WorkspaceTopologyCheck",

				Renderers: &[
					"Element/Maintain/WorkspaceTopology/Source/Library.rs",

					"Element/Maintain/WorkspaceTopology/Source/Render.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},

		Derivation {
			ID: "Maintain.SelfSolution",

			Version: "self-solution/1",

			Description: "Canonical self-solution fixed-point/parity/conformance certificate over the Carrier Ontology SelfSolution register",

			Verb: "Derivations",

			Section: Section::Artifacts,

			Artifact_Order: Some(26),

			Ledger: Ledger_Row {
				ID: "Maintain.SelfSolution",

				Domain: "Maintain",

				Producer: "Maintain SelfSolution",

				Source: "Element/Maintain/Configuration/Source/Derivation/SelfSolution.rs",

				Version: "self-solution/1",

				Schema: "Land.Certificate/1",

				Certificate: "",

				Inputs: &[
					"Substrate/Carrier/Source/Ontology/SelfSolution.rs",

					"Substrate/Carrier/Source/Ontology/SelfSolution/*.rs",

					"Substrate/Carrier/Source/Ontology.rs",

					"Substrate/Carrier/Source/ConnectorModel.rs",

					"Element/Common/TypeScript/Interface/Ontology/SelfSolution.ts",

					"Element/Maintain/Configuration/Source/Validate/Check/Self_Solution.rs",

					"Element/Maintain/Configuration/Source/Gate/Check/Surface/Self_Solution_Check.rs",
				],

				Outputs: &["Target/SelfSolution/SelfSolution.certificate.json"],

				Regen: "cargo run -q -p Maintain -- Derivations Emit --Only Maintain.SelfSolution",

				Policy: "BuildOnly",

				Certificate_Policy: "GateOnly",

				Gate: "SelfSolutionCheck",

				Renderers: &[
					"Element/Maintain/Configuration/Source/Derivation/SelfSolution.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},
	];

	static RESOLVED: std::sync::OnceLock<Vec<Derivation>> =
		std::sync::OnceLock::new();

	RESOLVED
		.get_or_init(|| {
			AUTHORED
				.iter()
				.map(|Row| {
					let mut Row = *Row;

					if Row.Section == Section::Generators {
						Row.Ledger = Generator_Ledger(Row.ID);
					}

					Row
				})
				.collect()
		})
		.as_slice()
}

/// Project the single authored `Generators()` row for `ID` into the ledger
/// shape used by `Derivation::Ledger` for `Section::Generators` rows.
fn Generator_Ledger(ID: &str) -> Ledger_Row {

	match Generators().iter().find(|Each| Each.ID == ID) {
		Some(Generator) => {
			Ledger_Row {
				ID: Generator.ID,

				Domain: Generator.Owner,

				Producer: Generator.Producer,

				Source: Generator.Source,

				Version: Generator.Version,

				Schema: Generator.Schema,

				Certificate: Generator.Certificate,

				Certificate_Policy: Generator.Certificate_Policy,

				Inputs: Generator.Inputs,

				Outputs: Generator.Outputs,

				Regen: Generator.Regen,

				Policy: Generator.Policy,

				Gate: Generator.Gate,

				Renderers: Generator.Renderers,

				Mechanism: Generator.Mechanism,

				Language: Generator.Language,
			}
		},

		None => Empty_Ledger,
	}
}

/// Declared artifact families that are not catalog derivations.
pub fn Other_Artifacts() -> &'static [Extra_Artifact] {

	static ROWS: &[Extra_Artifact] = &[
		Extra_Artifact {
			Order: 3,

			Ledger: Ledger_Row {
				ID: "Maintain.Template",

				Domain: "Maintain",

				Producer: "Maintain Template",

				Source: "Element/Maintain/Configuration/Source/Template/Run/Fn.rs",

				Version: "1.0.0",

				Schema: "Land.Template/1",

				Certificate: "",

				Inputs: &[
					".config/land/profiles.toml",

					"Element/Maintain/Configuration/Source/Template",

					"Element/Maintain/TemplateCore/Source",

					".vscode/land-config.json",
				],

				Outputs: &[
					".config/land/generated/Profile_Descriptors.rs",

					".config/land/generated/pairings.toml",

					".config/land/generated/aliases.toml",

					".config/land/generated/profiles",

					".npmrc",

					".cargo/config.toml",

					"Element/README.md",

					".env.Land*",

					".vscode/land-config.json",

					".gitignore",

					".prettierignore",

					"rustfmt.toml",

					".vscode/settings.json",
				],

				Regen: "cargo run -q -p Maintain -- Template",

				Policy: "CheckedIn",

				Certificate_Policy: "GateOnly",

				Gate: "TemplateCheck",

				Renderers: &[
					"Element/Maintain/Configuration/Source/Template/Run/Fn.rs",

					"Element/Maintain/Configuration/Source/Template/Profiles/Render/Descriptors.rs",

					"Element/Maintain/Format/Source/Exclusion/Render.rs",

					"Element/Maintain/Configuration/Source/Template/EnvironmentLayerDescriptor/Render.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},

		Extra_Artifact {
			Order: 8,

			Ledger: Ledger_Row {
				ID: "Rest.Fact.TauriConfig",

				Domain: "Rest",

				Producer: "Rest::Fact::Upstream::TauriConfig",

				Source: "Element/Rest/Configuration/Source/Fact/Upstream/TauriConfig.rs",

				Version: "1.0.0",

				Schema: "Rest.Fact.TauriConfig/1",

				Certificate: "",

				Inputs: &["Element/Mountain/tauri.conf.json"],

				Outputs: &["Target/Knowledge.redb#Upstream.TauriConfig"],

				Regen: "cargo run -q -p Maintain -- Facts",

				Policy: "BuildOnly",

				Certificate_Policy: "GateOnly",

				Gate: "derivations",

				Renderers: &[
					"Element/Rest/Configuration/Source/Fact/Upstream/TauriConfig.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},

		Extra_Artifact {
			Order: 26,

			Ledger: Ledger_Row {
				ID: "Common.Build.Projections",

				Domain: "Common",

				Producer: "Common Build",

				Source: "Element/Common/Configuration/Build.rs",

				Version: "1",

				Schema: "Land.Common.Build/1",

				Certificate: "",

				Inputs: &[
					"Substrate/Hosted/Source/ErrorTaxonomy.rs",

					"Element/Common/Configuration/Source/Communication/Telemetry/Schema.rs",

					"Element/Common/Configuration/Source/Provider/Registration.rs",

					"Element/Common/Configuration/Source/Communication/Transport/Policy.rs",

					"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",
				],

				Outputs: &[
					"Element/Common/Configuration/Source/Generated/ErrorTaxonomy.rs",

					"Element/Common/Configuration/Source/Generated/TelemetrySchema.rs",

					"Element/Common/Configuration/Source/Generated/ProviderRegistration.rs",

					"Element/Common/Configuration/Source/Generated/TransportPolicy.rs",

					"Element/Common/TypeScript/Generated/TelemetrySchema.ts",

					"Element/Common/TypeScript/Generated/TelemetrySchema/Constants.ts",

					"Element/Common/TypeScript/Generated/ProviderRegistration/ProviderRegistration.ts",

					"Element/Common/TypeScript/Generated/TransportPolicy.ts",

					"Element/Common/TypeScript/Generated/TransportPolicy/Constants.ts",

					"Element/Common/TypeScript/Generated/TransportPolicy/Policy.ts",

					"Element/Common/TypeScript/Function/ErrorTaxonomy.ts",

					"Element/Common/TypeScript/Function/ErrorTaxonomy/Constants.ts",
				],

				Regen: "cargo build -p Common",

				Policy: "CheckedIn",

				Certificate_Policy: "GateOnly",

				Gate: "ownership",

				Renderers: &[
					"Element/Common/Configuration/Build.rs",

					"Substrate/Hosted/Source/ErrorTaxonomy.rs",

					"Element/Common/Configuration/Source/Communication/Telemetry/Schema.rs",

					"Element/Common/Configuration/Source/Provider/Registration.rs",

					"Element/Common/Configuration/Source/Communication/Transport/Policy.rs",
				],

				Mechanism: Mechanism::Quote,

				Language: Language::Rust,
			},
		},

		Extra_Artifact {
			Order: 29,

			Ledger: Ledger_Row {
				ID: "Mountain.ReactorConformance",

				Domain: "Mountain",

				Producer: "Mountain ReactorConformance",

				Source: "Element/Mountain/Configuration/Source/IPC/ReactorConformance/Report/Export.rs",

				Version: "3",

				Schema: "Land.Derived.ReactorConformanceCertificate/2",

				Certificate: "",

				Inputs: &[
					"Element/Mountain/Configuration/Source/IPC/ReactorConformance.rs",

					"Element/Mountain/Configuration/Source/IPC/ReactorConformance/Report.rs",

					"Element/Mountain/Configuration/Source/IPC/ReactorConformance/Report/Export.rs",
				],

				Outputs: &[
					"Target/Knowledge.redb#DerivedReactorConformanceCertificate",
				],

				Regen: "LAND_CONFORMANCE_WRITE=1 cargo test -p Mountain --offline --lib --features ReactorBackend ReactorConformance -- IPC::ReactorConformance",

				Policy: "BuildOnly",

				Certificate_Policy: "GateOnly",

				Gate: "ownership",

				Renderers: &[
					"Element/Mountain/Configuration/Source/IPC/ReactorConformance/Report/Export.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},

		Extra_Artifact {
			Order: 33,

			Ledger: Ledger_Row {
				ID: "Rest.Fact.Upstream.Contribution",

				Domain: "Rest",

				Producer: "Rest Fact",

				Source: "Element/Rest/Configuration/Source/Fact/Upstream/Contribution/Projection.rs",

				Version: "1",

				Schema: "Land.Rest.Fact.Contribution/1",

				Certificate: "",

				Inputs: &[
					"Target/Knowledge.redb#Upstream.Contribution",

					"Element/Rest/Configuration/Source/Fact/Upstream/Contribution.rs",
				],

				Outputs: &[
					"Element/Mountain/Configuration/Generated/ConfigurationModel.rs",

					"Element/Mountain/Configuration/Generated/ContributionRegistry.rs",

					"Element/Sky/Source/Generated/ContributionRegistry.ts",

					"Target/Knowledge.redb#DerivedContributionRegistry",

					"Target/Knowledge.redb#DerivedConfigurationModel",
				],

				Regen: "cargo run -q -p Maintain -- Facts",

				Policy: "Mixed",

				Certificate_Policy: "GateOnly",

				Gate: "facts",

				Renderers: &[
					"Element/Rest/Configuration/Source/Fact/Upstream/Contribution/Projection.rs",

					"Element/Rest/Configuration/Source/Fact/Upstream/Contribution/ConfigurationModel.rs",
				],

				Mechanism: Mechanism::Quote,

				Language: Language::Rust,
			},
		},

		Extra_Artifact {
			Order: 38,

			Ledger: Ledger_Row {
				ID: "Mountain.Consumer.RestConfigurationModel",

				Domain: "Mountain",

				Producer: "Mountain Consumer RestConfigurationModel",

				Source: "Element/Mountain/Configuration/Source/Library.rs",

				Version: "1",

				Schema: "Land.Mountain.Consumer/1",

				Certificate: "",

				Inputs: &[
					"Element/Mountain/Configuration/Generated/ConfigurationModel.rs",

					"Element/Mountain/Configuration/Generated/Surface/Surfaces.rs",

					"Element/Mountain/Configuration/Generated/Transport/Manifest.rs",

					"Element/Mountain/Configuration/Generated/Transport/SurfaceDescriptor.rs",

					"Element/Mountain/Configuration/Generated/FeatureCore/Manifest.rs",

					"Element/Mountain/Configuration/Generated/Fact/Keys.rs",

					"Element/Mountain/Configuration/Generated/Fact/VSCodeAPI.rs",

					"Element/Mountain/Configuration/Generated/Fact/VSCodeDts.rs",

					"Element/Mountain/Configuration/Generated/Fact/LanguageAssociations.rs",

					"Element/Mountain/Configuration/Generated/Asset/Tables.rs",

					"Element/Mountain/Configuration/Generated/IPC/CommandWire.rs",
				],

				Outputs: &[],

				Regen: "cargo build -p Mountain",

				Policy: "DirectiveOnly",

				Certificate_Policy: "DirectiveOnly",

				Gate: "ownership",

				Renderers: &[
					"Element/Mountain/Configuration/Source/Library.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},

		Extra_Artifact {
			Order: 39,

			Ledger: Ledger_Row {
				ID: "Mountain.Consumer.RestContributionRegistry",

				Domain: "Mountain",

				Producer: "Mountain Consumer RestContributionRegistry",

				Source: "Element/Mountain/Configuration/Source/Command/Registry.rs",

				Version: "1",

				Schema: "Land.Mountain.Consumer/1",

				Certificate: "",

				Inputs: &[
					"Element/Mountain/Configuration/Generated/ContributionRegistry.rs",

					"Element/Mountain/Configuration/Generated/Rest/Commands.rs",
				],

				Outputs: &[],

				Regen: "cargo build -p Mountain",

				Policy: "DirectiveOnly",

				Certificate_Policy: "DirectiveOnly",

				Gate: "ownership",

				Renderers: &[
					"Element/Mountain/Configuration/Source/Command/Registry.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},

		Extra_Artifact {
			Order: 40,

			Ledger: Ledger_Row {
				ID: "Mountain.Consumer.RestVSCodeFacts",

				Domain: "Mountain",

				Producer: "Mountain Consumer RestVSCodeFacts",

				Source: "Element/Mountain/Configuration/Source/Environment/Language/ReactorProviders/Providers/Catalog.rs",

				Version: "1",

				Schema: "Land.Mountain.Consumer/1",

				Certificate: "",

				Inputs: &[
					"Element/Mountain/Configuration/Generated/Fact/VSCodeAPI.rs",

					"Element/Mountain/Configuration/Generated/Fact/VSCodeDts.rs",
				],

				Outputs: &[],

				Regen: "cargo build -p Mountain",

				Policy: "DirectiveOnly",

				Certificate_Policy: "DirectiveOnly",

				Gate: "ownership",

				Renderers: &[
					"Element/Mountain/Configuration/Source/Environment/Language/ReactorProviders/Providers/Catalog.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},

		Extra_Artifact {
			Order: 41,

			Ledger: Ledger_Row {
				ID: "Rest.Fact.Upstream.VSCodeSchema",

				Domain: "Rest",

				Producer: "Rest Inspect Fact",

				Source: "Element/Rest/Configuration/Source/Fact/Upstream/VSCodeSchema/Write.rs",

				Version: "1",

				Schema: "Land.Rest.Fact.VSCodeSchema/1",

				Certificate: "",

				Inputs: &[
					"Element/Rest/Configuration/Source/Fact/Upstream/VSCodeSchema/Write.rs",

					"Target/Knowledge.redb#Upstream.VSCodeAPI",

					"Target/Knowledge.redb#Upstream.VSCodeDTS",

					"Target/Knowledge.redb#Upstream.VSCodeDTSSurface",
				],

				Outputs: &[
					"Element/Mountain/Configuration/Generated/Fact/VSCodeAPI.rs",

					"Element/Mountain/Configuration/Generated/Fact/VSCodeDts.rs",
				],

				Regen: "cargo run -q -p Maintain -- Facts",

				Policy: "CheckedIn",

				Certificate_Policy: "GateOnly",

				Gate: "facts",

				Renderers: &[
					"Element/Rest/Configuration/Source/Fact/Upstream/VSCodeSchema/Write.rs",
				],

				Mechanism: Mechanism::Quote,

				Language: Language::Rust,
			},
		},

		Extra_Artifact {
			Order: 42,

			Ledger: Ledger_Row {
				ID: "Maintain.Registry",

				Domain: "Maintain",

				Producer: "Maintain Registry",

				Source: "Element/Maintain/Configuration/Source/Registry/Projection.rs",

				Version: "1",

				Schema: "Land.Derived.GenerationRegistry/1",

				Certificate: "",

				Inputs: &[
					"Element/Maintain/Configuration/Source/Registry.rs",

					"Element/Maintain/Configuration/Source/Registry",

					"Element/Maintain/Configuration/Source/Registry/Projection.rs",

					"Element/Maintain/GeneratorRegistry/Source/Library.rs",
				],

				Outputs: &["Target/Knowledge.redb#DerivedGenerationRegistry"],

				Regen: "cargo run -q -p Maintain -- Build --Profile debug-mountain",

				Policy: "BuildOnly",

				Certificate_Policy: "GateOnly",

				Gate: "derivations",

				Renderers: &[
					"Element/Maintain/Configuration/Source/Registry/Projection.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},
	];

	ROWS
}

/// Look up a catalog derivation by domain id.
pub fn Find_Derivation(ID: &str) -> Option<&'static Derivation> {

	Derivations().iter().find(|Each| Each.ID == ID)
}

/// Registry-backed CLI verbs derived from `Codegen`, `Derivations` and the
/// `Verb` of every derivation row.
pub fn CLI_Verbs() -> Vec<CLI_Verb> {

	let mut Out: Vec<CLI_Verb> = vec![
		CLI_Verb {
			Name: "Codegen",

			Description: "Run one code generator over the tree",

			Kind: CLI_Kind::Codegen,
		},

		CLI_Verb {
			Name: "Derivations",

			Description: "List, emit or check the registered derivation domains",

			Kind: CLI_Kind::Derivations,
		},
	];

	for Each in Derivations() {
		if Each.Verb.is_empty()

			|| Out.iter().any(|Known| Known.Name == Each.Verb)

		{
			continue;
		}

		Out.push(CLI_Verb {
			Name: Each.Verb,
			Description: Each.Description,
			Kind: CLI_Kind::Domain,
		});
	}

	Out
}

/// Validates one owner row: Name and Root are required.
pub fn Validate_Owner(Body: &Owner) -> Result<(), String> {

	if Body.Name.trim().is_empty() || Body.Root.trim().is_empty() {
		return Err(format!(
			"generator-registry owner `{}`: Name and Root are required",

			Body.Name
		));
	}

	Ok(())
}

/// Validates one ledger finding row: ID, Detail and Mode=Report are required.
pub fn Validate_Ledger_Finding(Body: &Ledger_Finding) -> Result<(), String> {

	if Body.ID.trim().is_empty()

		|| Body.Detail.trim().is_empty()

		|| Body.Mode != "Report"
	{
		return Err(format!(
			"generator-registry finding `{}`: ID, Detail and Mode=Report are required",

			Body.ID
		));
	}

	Ok(())
}

/// Validates one ledger row: identity, domain, producer, source, version,
/// schema and Renderers are required.
pub fn Validate_Ledger_Row(Body: &Ledger_Row) -> Result<(), String> {

	if Body.ID.trim().is_empty()

		|| Body.Domain.trim().is_empty()

		|| Body.Producer.trim().is_empty()

		|| Body.Source.trim().is_empty()

		|| Body.Version.trim().is_empty()

		|| Body.Schema.trim().is_empty()

		|| Body.Renderers.is_empty()

	{
		return Err(format!(
			"generator-registry ledger row `{}`: ID, Domain, Producer, Source, Version, Schema and Renderers are required",

			Body.ID
		));
	}

	Ok(())
}

/// Validates one generator row: identity, owner, producer, source, version,
/// schema, policy, status, model and Renderers are required.
pub fn Validate_Generator(Body: &Generator) -> Result<(), String> {

	if Body.ID.trim().is_empty()

		|| Body.Owner.trim().is_empty()

		|| Body.Producer.trim().is_empty()

		|| Body.Source.trim().is_empty()

		|| Body.Version.trim().is_empty()

		|| Body.Schema.trim().is_empty()

		|| Body.Policy.trim().is_empty()

		|| Body.Status.trim().is_empty()

		|| Body.Model.trim().is_empty()

		|| Body.Renderers.is_empty()

	{
		return Err(format!(
			"generator-registry generator `{}`: ID, Owner, Producer, Source, Version, Schema, Policy, Status, Model and Renderers are required",

			Body.ID
		));
	}

	Ok(())
}

/// Validates one derivation row: ID, Version and Description are required.
pub fn Validate_Derivation(Body: &Derivation) -> Result<(), String> {

	if Body.ID.trim().is_empty()

		|| Body.Version.trim().is_empty()

		|| Body.Description.trim().is_empty()

	{
		return Err(format!(
			"generator-registry derivation `{}`: ID, Version and Description are required",

			Body.ID
		));
	}

	Ok(())
}

/// Validates one declared extra artifact: its ledger row is required.
pub fn Validate_Extra_Artifact(Body: &Extra_Artifact) -> Result<(), String> {

	Validate_Ledger_Row(&Body.Ledger)
}

/// Validates one input declaration: Value is required.
pub fn Validate_Input_Declaration(
	Body: &Input_Declaration,
) -> Result<(), String> {

	if Body.Value.trim().is_empty() {
		return Err(String::from(
			"generator-registry input declaration: Value is required",
		));
	}

	Ok(())
}

/// Validates one CLI verb row: Name and Description are required.
pub fn Validate_CLI_Verb(Body: &CLI_Verb) -> Result<(), String> {

	if Body.Name.trim().is_empty() || Body.Description.trim().is_empty() {
		return Err(format!(
			"generator-registry CLI verb `{}`: Name and Description are required",

			Body.Name
		));
	}

	Ok(())
}

// Canonical owner-row Container kind (`Body = Owner`).
Carrier::Define_Container_Kind!(
	OwnerKind,

	"GeneratorRegistryOwner",

	Owner,

	Columns = ["Name", "Root", "Provides"],

	Validate = Validate_Owner
);

/// Canonical Container row for one owner row.
pub type OwnerRow = Carrier::Row<OwnerKind>;

// Canonical ledger-finding-row Container kind (`Body = Ledger_Finding`).
Carrier::Define_Container_Kind!(
	LedgerFindingKind,

	"GeneratorRegistryFinding",

	Ledger_Finding,

	Columns = ["ID", "Detail", "Mode", "Writers"],

	Validate = Validate_Ledger_Finding
);

/// Canonical Container row for one ledger finding row.
pub type FindingRow = Carrier::Row<LedgerFindingKind>;

// Canonical ledger-row Container kind (`Body = Ledger_Row`).
Carrier::Define_Container_Kind!(
	LedgerRowKind,

	"GeneratorRegistryLedgerRow",

	Ledger_Row,

	Columns = [
		"ID",

		"Domain",

		"Producer",

		"Source",

		"Version",

		"Schema",

		"Certificate",

		"Certificate_Policy",

		"Inputs",

		"Outputs",

		"Regen",

		"Policy",

		"Gate",

		"Renderers",

		"Mechanism",

		"Language"
	],

	Validate = Validate_Ledger_Row
);

/// Canonical Container row for one ledger row.
pub type LedgerRow = Carrier::Row<LedgerRowKind>;

// Canonical generator-row Container kind (`Body = Generator`).
Carrier::Define_Container_Kind!(
	GeneratorKind,

	"GeneratorRegistryGenerator",

	Generator,

	Columns = [
		"ID",

		"Owner",

		"Producer",

		"Source",

		"Version",

		"Schema",

		"Certificate",

		"Certificate_Policy",

		"Regen",

		"Policy",

		"Status",

		"Model",

		"Inputs",

		"Outputs",

		"Renderer",

		"Effect",

		"Gate",

		"Verb",

		"Renderers",

		"Mechanism",

		"Language"
	],

	Validate = Validate_Generator
);

/// Canonical Container row for one generator row.
pub type GeneratorRow = Carrier::Row<GeneratorKind>;

// Canonical derivation-row Container kind (`Body = Derivation`).
Carrier::Define_Container_Kind!(
	DerivationKind,

	"GeneratorRegistryDerivation",

	Derivation,

	Columns = [
		"ID",

		"Version",

		"Description",

		"Verb",

		"Section",

		"Artifact_Order",

		"Ledger"
	],

	Validate = Validate_Derivation
);

/// Canonical Container row for one derivation row.
pub type DerivationRow = Carrier::Row<DerivationKind>;

// Canonical extra-artifact-row Container kind (`Body = Extra_Artifact`).
Carrier::Define_Container_Kind!(
	ExtraArtifactKind,

	"GeneratorRegistryExtraArtifact",

	Extra_Artifact,

	Columns = ["Order", "Ledger"],

	Validate = Validate_Extra_Artifact
);

/// Canonical Container row for one extra artifact row.
pub type ExtraArtifactRow = Carrier::Row<ExtraArtifactKind>;

// Canonical input-declaration Container kind (`Body = Input_Declaration`).
Carrier::Define_Container_Kind!(
	InputDeclarationKind,

	"GeneratorRegistryInputDeclaration",

	Input_Declaration,

	Columns = ["Kind", "Value"],

	Validate = Validate_Input_Declaration
);

/// Canonical Container row for one input declaration.
pub type InputDeclarationRow = Carrier::Row<InputDeclarationKind>;

// Canonical CLI-verb-row Container kind (`Body = CLI_Verb`).
Carrier::Define_Container_Kind!(
	CLIVerbKind,

	"GeneratorRegistryCLIVerb",

	CLI_Verb,

	Columns = ["Name", "Description", "Kind"],

	Validate = Validate_CLI_Verb
);

/// Canonical Container row for one registry CLI verb.
pub type CLIVerbRow = Carrier::Row<CLIVerbKind>;

impl Owner {

	/// Wraps this owner row as one canonical Container row.
	pub fn As_Container(&self) -> OwnerRow {
		OwnerRow::From_Body(format!("Owner/{}", self.Name), *self)
	}
}

impl Ledger_Finding {

	/// Wraps this ledger finding row as one canonical Container row.
	pub fn As_Container(&self) -> FindingRow {
		FindingRow::From_Body(format!("Finding/{}", self.ID), *self)
	}
}

impl Ledger_Row {

	/// Wraps this ledger row as one canonical Container row.
	pub fn As_Container(&self) -> LedgerRow {
		LedgerRow::From_Body(format!("Ledger/{}", self.ID), *self)
	}
}

impl Generator {

	/// Wraps this generator row as one canonical Container row.
	pub fn As_Container(&self) -> GeneratorRow {
		GeneratorRow::From_Body(format!("Generator/{}", self.ID), *self)
	}
}

impl Derivation {

	/// Wraps this derivation row as one canonical Container row.
	pub fn As_Container(&self) -> DerivationRow {
		DerivationRow::From_Body(format!("Derivation/{}", self.ID), *self)
	}
}

impl Extra_Artifact {

	/// Wraps this extra artifact row as one canonical Container row.
	pub fn As_Container(&self) -> ExtraArtifactRow {
		ExtraArtifactRow::From_Body(
			format!("Artifact/{}", self.Ledger.ID),

			*self,
		)
	}
}

impl Input_Declaration {

	/// Wraps this input declaration as one canonical Container row.
	pub fn As_Container(&self) -> InputDeclarationRow {
		InputDeclarationRow::From_Body(
			format!("Input:{}:{}", self.Kind.Label(), self.Value),

			*self,
		)
	}
}

impl CLI_Verb {

	/// Wraps this CLI verb row as one canonical Container row.
	pub fn As_Container(&self) -> CLIVerbRow {
		CLIVerbRow::From_Body(format!("CLIVerb/{}", self.Name), *self)
	}
}

/// Validates one typed emission exemption: Source, Reason, Owner and Task are required.
pub fn Validate_Emission_Exemption(Body: &Emission_Exemption) -> Result<(), String> {

	if Body.Source.trim().is_empty()

		|| Body.Reason.trim().is_empty()

		|| Body.Owner.trim().is_empty()

		|| Body.Task.trim().is_empty()

	{
		return Err(String::from(
			"generator-registry emission exemption: Source, Reason, Owner and Task are required",
		));
	}

	Ok(())
}

/// Validates one emission baseline row: Source is required and Count is positive.
pub fn Validate_Emission_Baseline(Body: &Emission_Baseline) -> Result<(), String> {

	if Body.Source.trim().is_empty() || Body.Count == 0 {
		return Err(format!(
			"generator-registry emission baseline `{}`: Source is required and Count must be positive",

			Body.Source
		));
	}

	Ok(())
}

// Canonical emission-exemption Container kind (`Body = Emission_Exemption`).
Carrier::Define_Container_Kind!(
	EmissionExemptionKind,

	"GeneratorRegistryEmissionExemption",

	Emission_Exemption,

	Columns = ["Source", "Pattern", "Kind", "Reason", "Owner", "Task"],

	Validate = Validate_Emission_Exemption
);

/// Canonical Container row for one typed emission exemption.
pub type EmissionExemptionRow = Carrier::Row<EmissionExemptionKind>;

// Canonical emission-baseline Container kind (`Body = Emission_Baseline`).
Carrier::Define_Container_Kind!(
	EmissionBaselineKind,

	"GeneratorRegistryEmissionBaseline",

	Emission_Baseline,

	Columns = ["Source", "Pattern", "Count"],

	Validate = Validate_Emission_Baseline
);

/// Canonical Container row for one emission baseline row.
pub type EmissionBaselineRow = Carrier::Row<EmissionBaselineKind>;

impl Emission_Exemption {

	/// Wraps this exemption row as one canonical Container row.
	pub fn As_Container(&self) -> EmissionExemptionRow {
		EmissionExemptionRow::From_Body(
			format!("EmissionExemption/{}:{}", self.Source, self.Pattern.Label()),

			*self,
		)
	}
}

impl Emission_Baseline {

	/// Wraps this baseline row as one canonical Container row.
	pub fn As_Container(&self) -> EmissionBaselineRow {
		EmissionBaselineRow::From_Body(
			format!("EmissionBaseline/{}:{}", self.Source, self.Pattern.Label()),

			*self,
		)
	}
}
