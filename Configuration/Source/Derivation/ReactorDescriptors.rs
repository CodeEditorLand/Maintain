//! # Derivation::ReactorDescriptors: derive and validate the Reactor descriptor tables
//!
//! ## Contract
//!
//! - `Domain` is a `Hosted::Derivation::Domain` over five canonical authored
//!   sources: `Common::IPC::Channel`'s `DefineChannels!` table and `Priority`
//!   match (`Channel.rs`, `Priority/Priority.rs`), `Store::Foundation::
//!   Vocabulary`'s `IPC` wire constants (`Vocabulary.rs`), and the compact
//!   `Rows::ROWS` policy tables of `ReactorCommands` and
//!   `ReactorDomainCommands`.
//! - `Derive` parses those sources with `syn` (never pattern-matching source
//!   text) and independently derives, for every authored row, the columns the
//!   Mountain compile-time expansion produces: `wire` from `channel.AsStr()`,
//!   `lane` from `channel.Priority()`, the capability id from the naming policy
//!   (dotted wire; the file table's three verb shortenings), and the fixed
//!   `result`/`cancel`/`feature_gate`/`fallback` columns.
//! - `Output` is the typed inventory (`Tables` → `Rows` → `Args`) plus one
//!   `CheckRow` per invariant and a `Problems` list mirroring every error row.
//!   Invariants: channel membership in the Common table, Store vocabulary
//!   coverage for every derived wire, strict ascending wire order, unique
//!   channels and wires, capability policy agreement, non-empty target and
//!   result layout, argument-shape validity (positional order, non-empty unique
//!   names, no required argument after an optional one), and domain
//!   `context`/`contract` closed vocabularies.
//! - `Provenance` stamps the canonical `Land.Certificate/1` fields with
//!   `Generator = "Maintain ReactorDescriptors"`, the `Gate` regeneration
//!   command and policy `DirectiveOnly` (no artifacts are emitted; the
//!   certificate records the derived inventory and checks).
//! - The domain is registered in `Derivation::Catalog` as
//!   `Maintain.ReactorDescriptors`; `Gate::Derivation::ReactorDescriptorsCheck`
//!   runs it and fails on any error row.
//!
//! ## Limits
//!
//! - This domain validates metadata shape and derivation policy only; handler
//!   behavior and argument decoding stay with the Mountain handlers, decoders
//!   and behavioural tests.
//! - The authored policy that cannot be derived from the canonical tables
//!   (`args`, `result_layout`, `target`, `capability` text, `context`,
//!   `contract`) is checked for validity, not independently invented; the
//!   capability text is checked against the naming policy.
//! - Sources are read as authored Rust; a source that does not parse is a typed
//!   `Error::Fn` refusal, never a silent zero-row success.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use Hosted::Derivation::{
	Certificate,
	Context,
	Domain as Derivation_Domain,
	Error,
	Fingerprint,
	Severity,
};

/// Stable domain id.
pub const Domain_ID:&str = "Maintain.ReactorDescriptors";

/// Semantic version of the derivation output; bump when the derived inventory
/// or check set can change.
pub const Domain_Version:&str = "1";

/// Provenance generator name.
pub const Generator:&str = "Maintain ReactorDescriptors";

/// Regeneration/verification command recorded in the certificate.
pub const Regen_Command:&str = "cargo run -q -p Maintain -- Gate";

/// Canonical repository-relative inputs, in fingerprint order.
pub const Inputs:&[&str] = &[
	"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",

	"Element/Common/Configuration/Source/Workbench/IPC/Channel/Priority/Priority.rs",

	"Substrate/Store/Source/Foundation/Vocabulary.rs",

	"Element/Mountain/Configuration/Source/IPC/ReactorCommands/Descriptor/Rows.rs",

	"Element/Mountain/Configuration/Source/IPC/ReactorDomainCommands/Descriptor/Rows.rs",
];

/// Input of the Reactor descriptor derivation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Input {

	/// The Land root.
	pub Root:PathBuf,
}

impl Input {

	/// Construct the input for a repository root.
	pub fn New(Root:PathBuf) -> Self { Input { Root } }
}

/// One derived argument row.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Argument {

	/// Human-facing argument name.
	pub Name:String,

	/// Canonical source spelling (`Positional(0)`, `Named("x")` or
	/// `Field { index:1, key:"recursive" }`).
	pub Source:String,

	/// Declared argument kind (`Path`, `String`, `JSON`, `Bool`, `Number`,
	/// `Content`).
	pub Kind:String,

	/// Whether a missing argument is an error.
	pub Required:bool,
}

/// One derived descriptor row: the metadata the Mountain compile-time
/// expansion must produce for one authored `Rows::ROWS` row.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Row {

	/// Derived wire method string (`channel.AsStr()`).
	pub Wire:String,

	/// Common channel variant name.
	pub Channel:String,

	/// Derived scheduler lane (`channel.Priority()`).
	pub Lane:String,

	/// Authored capability id, checked against the naming policy.
	pub Capability:String,

	/// Authored handler or router target.
	pub Target:String,

	/// Fixed result encoding (`JSON`).
	pub Result:String,

	/// Authored human-readable result layout.
	pub Result_Layout:String,

	/// Fixed cancellation policy (`None`).
	pub Cancel:String,

	/// Fixed feature gate (`ReactorCommands` or `ReactorDomainCommands`).
	pub Feature_Gate:String,

	/// Fixed fallback policy (`Legacy`).
	pub Fallback:String,

	/// Authored runtime context name; empty for the file table.
	pub Context:String,

	/// Authored routing contract name; empty for the file table.
	pub Contract:String,

	/// Authored argument specs.
	pub Args:Vec<Argument>,
}

/// One derived descriptor table.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Table {

	/// Table name (`ReactorCommands` or `ReactorDomainCommands`).
	pub Name:String,

	/// Number of derived rows.
	pub Row_Count:usize,

	/// Derived rows in authored order.
	pub Rows:Vec<Row>,
}

/// Typed output of the Reactor descriptor derivation.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Output {

	/// Derived file table first, then the derived domain table.
	pub Tables:Vec<Table>,

	/// One check row per table invariant; `Level` is `pass` or `error`.
	pub Checks:Vec<crate::Tools::Derive::CheckRow>,

	/// Every error row's message, in check order.
	pub Problems:Vec<String>,
}

/// The Reactor descriptor derivation domain.
pub struct Domain;

impl Derivation_Domain for Domain {

	type Input = Input;

	type Output = Output;

	const ID:&'static str = Domain_ID;

	const VERSION:&'static str = Domain_Version;

	fn Fingerprint(Input:&Self::Input) -> Result<Fingerprint, Error> {
		use Hosted::Derivation::Incremental::Part;

		let mut Parts:Vec<Part> = Vec::with_capacity(Inputs.len() + 2);

		Parts.push(Part::Text(Self::ID));

		Parts.push(Part::Text(Self::VERSION));

		for Relative in Inputs {
			Parts.push(Part::Labeled(*Relative, Input.Root.join(Relative)));
		}

		Hosted::Derivation::Incremental::Fingerprint_Of(
			Self::ID,

			Self::VERSION,

			&Input.Root.to_string_lossy(),

			&Parts,
		)
	}

	fn Derive(
		Input:&Self::Input,

		Context:&Context<'_>,
	) -> Result<Self::Output, Error> {
		let Output =
			Derive_All(&Input.Root).map_err(|Why| Error::Fn(Self::ID, Why))?;

		for Problem in &Output.Problems {
			Context.Finding(
				Severity::Error,

				"reactor-descriptors",

				Problem.clone(),

				None,
			);
		}

		Ok(Output)
	}

	fn Encode(Output:&Self::Output) -> Option<Vec<u8>> {
		serde_json::to_vec(Output).ok()
	}

	fn Decode(Bytes:&[u8]) -> Option<Self::Output> {
		serde_json::from_slice(Bytes).ok()
	}

	fn Provenance(
		_Input:&Self::Input,

		Output:&Self::Output,

		Certificate:&mut Certificate,
	) {
		Stamp(Output, Certificate);
	}
}

/// Fill the canonical provenance fields of one Reactor descriptor certificate.
pub fn Stamp(Output:&Output, Certificate:&mut Certificate) {

	let Count = |Level:&str| {
		Output.Checks.iter().filter(|Each| Each.Level == Level).count()
	};

	let Errors = Count("error");

	let Warnings = Count("warning");

	let Rows:usize = Output.Tables.iter().map(|Each| Each.Row_Count).sum();

	Certificate.Generator = Generator.to_string();

	Certificate.Regen = Regen_Command.to_string();

	Certificate.Policy = String::from("DirectiveOnly");

	Certificate.Invariants = vec![Hosted::Certificate::Invariant {
		ID:String::from("ReactorDescriptors"),

		Ok:Errors == 0,

		Detail:format!(
			"tables={} rows={Rows} errors={Errors} warnings={Warnings} pass={}",

			Output.Tables.len(),

			Count("pass")
		),
	}];

	let mut Metadata = BTreeMap::new();

	Metadata
		.insert(String::from("Tables"), serde_json::json!(Output.Tables.len()));

	Metadata.insert(String::from("Rows"), serde_json::json!(Rows));

	Metadata.insert(String::from("Errors"), serde_json::json!(Errors));

	Metadata.insert(String::from("Warnings"), serde_json::json!(Warnings));

	Metadata.insert(
		String::from("RowCounts"),

		serde_json::json!(
			Output
				.Tables
				.iter()
				.map(|Each| {
					serde_json::json!({
						"Rows":Each.Row_Count,
						"Table":Each.Name,
					})
				})
				.collect::<Vec<_>>()
		),
	);

	Certificate.Metadata = Metadata;
}

/// Which authored descriptor table is being derived.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Table_Kind {

	File,

	Domain,
}

/// One `Variant => "wire"` row parsed from `DefineChannels!`.
struct Channel_Entry {

	Variant:String,

	Wire:String,
}

impl syn::parse::Parse for Channel_Entry {

	fn parse(Input:syn::parse::ParseStream<'_>) -> syn::Result<Self> {
		let Variant:syn::Ident = Input.parse()?;

		Input.parse::<syn::Token![=>]>()?;

		let Wire:syn::LitStr = Input.parse()?;

		Ok(Channel_Entry { Variant:Variant.to_string(), Wire:Wire.value() })
	}
}

/// One authored argument parsed from `Rows.rs`.
struct Source_Arg {

	Name:String,

	Source:String,

	Kind:String,

	Required:bool,
}

/// One authored row parsed from `Rows.rs`.
struct Source_Row {

	Channel:String,

	Args:Vec<Source_Arg>,

	Result_Layout:String,

	Target:String,

	Capability:String,

	Context:Option<String>,

	Contract:Option<String>,
}

/// Derive both tables and their checks from the repository root.
///
/// # Errors
///
/// Returns a refusal when a canonical input cannot be read or parsed or when a
/// row references a channel absent from the Common table.
pub fn Derive_All(Root:&Path) -> Result<Output, String> {

	let Channel_Source = Read_Input(Root, Inputs[0])?;

	let Priority_Source = Read_Input(Root, Inputs[1])?;

	let Vocabulary_Source = Read_Input(Root, Inputs[2])?;

	let File_Source = Read_Input(Root, Inputs[3])?;

	let Domain_Source = Read_Input(Root, Inputs[4])?;

	let Channels:Vec<Channel_Entry> = Parse_Channels(&Channel_Source)?;

	let mut Channel_Wires:BTreeMap<String, String> = BTreeMap::new();

	for Each in &Channels {
		if Channel_Wires
			.insert(Each.Variant.clone(), Each.Wire.clone())
			.is_some()

		{
			return Err(format!(
				"Common channel table declares `{}` more than once",

				Each.Variant
			));
		}
	}

	let (Lanes, Default_Lane) = Parse_Priority(&Priority_Source)?;

	let Vocabulary = Parse_Vocabulary(&Vocabulary_Source)?;

	let mut Vocabulary_By_Wire:BTreeMap<String, String> = BTreeMap::new();

	for (Name, Wire) in &Vocabulary {
		Vocabulary_By_Wire.insert(Wire.clone(), Name.clone());
	}

	let File_Rows = Parse_Source_Rows(&File_Source, "ReactorCommands/Rows.rs")?;

	let Domain_Rows =
		Parse_Source_Rows(&Domain_Source, "ReactorDomainCommands/Rows.rs")?;

	let Facts = Table_Facts {
		Channel_Wires:&Channel_Wires,

		Lanes:&Lanes,

		Default_Lane:&Default_Lane,

		Vocabulary_By_Wire:&Vocabulary_By_Wire,
	};

	let (File_Table, File_Checks) =
		Derive_Table("ReactorCommands", Table_Kind::File, &File_Rows, &Facts)?;

	let (Domain_Table, Domain_Checks) = Derive_Table(
		"ReactorDomainCommands",

		Table_Kind::Domain,

		&Domain_Rows,

		&Facts,
	)?;

	let Checks:Vec<crate::Tools::Derive::CheckRow> =
		File_Checks.into_iter().chain(Domain_Checks).collect();

	let Problems:Vec<String> = Checks
		.iter()
		.filter(|Each| Each.Level == "error")
		.map(|Each| format!("{}: {}", Each.Check, Each.Detail))
		.collect();

	Ok(Output { Tables:vec![File_Table, Domain_Table], Checks, Problems })
}

/// Canonical facts parsed once and shared by both table derivations.
struct Table_Facts<'a> {

	Channel_Wires:&'a BTreeMap<String, String>,

	Lanes:&'a BTreeMap<String, String>,

	Default_Lane:&'a str,

	Vocabulary_By_Wire:&'a BTreeMap<String, String>,
}

/// Read one canonical input relative to the Land root.
fn Read_Input(Root:&Path, Relative:&str) -> Result<String, String> {

	let At = Root.join(Relative);

	std::fs::read_to_string(&At)
		.map_err(|Why| format!("{}: {Why}", At.display()))
}

/// Parse the `DefineChannels! { Variant => "wire", ... }` table.
fn Parse_Channels(Source:&str) -> Result<Vec<Channel_Entry>, String> {

	let File =
		syn::parse_file(Source).map_err(|Why| format!("Channel.rs: {Why}"))?;

	for Item in &File.items {
		let syn::Item::Macro(Invocation) = Item else {
			continue;
		};

		let Is_Channels = Invocation
			.mac
			.path
			.segments
			.last()
			.is_some_and(|Segment| Segment.ident == "DefineChannels");

		if !Is_Channels {
			continue;
		}

		let Parser = syn::punctuated::Punctuated::<
			Channel_Entry,

			syn::Token![,],

		>::parse_terminated;

		let Entries =
			syn::parse::Parser::parse2(Parser, Invocation.mac.tokens.clone())
				.map_err(|Why| format!("DefineChannels!: {Why}"))?;

		return Ok(Entries
			.into_iter()
			.map(|Each| Channel_Entry { Variant:Each.Variant, Wire:Each.Wire })
			.collect());
	}

	Err(String::from("Channel.rs: DefineChannels! table not found"))
}

/// Parse the `Priority` match into a variant → lane map and the wildcard
/// default lane.
fn Parse_Priority(
	Source:&str,
) -> Result<(BTreeMap<String, String>, String), String> {

	let File =
		syn::parse_file(Source).map_err(|Why| format!("Priority.rs: {Why}"))?;

	let mut Lanes:BTreeMap<String, String> = BTreeMap::new();

	let mut Default_Lane:Option<String> = None;

	for Item in &File.items {
		let syn::Item::Impl(Implementation) = Item else {
			continue;
		};

		for Each in &Implementation.items {
			let syn::ImplItem::Fn(Function) = Each else {
				continue;
			};

			if Function.sig.ident != "Priority" {
				continue;
			}

			let mut Found:Option<&syn::ExprMatch> = None;

			for Statement in &Function.block.stmts {
				if let syn::Stmt::Expr(syn::Expr::Match(Matched), _) = Statement
				{
					Found = Some(Matched);
				}
			}

			let Some(Matched) = Found else {
				continue;
			};

			for Arm in &Matched.arms {
				let Some(Lane) = Expr_Last_Ident(&Arm.body) else {
					continue;
				};

				let Names = Pattern_Names(&Arm.pat);

				if Names.is_empty() {
					Default_Lane = Some(Lane);
				} else {
					for Name in Names {
						Lanes.insert(Name, Lane.clone());
					}
				}
			}
		}
	}

	let Default_Lane = Default_Lane.ok_or_else(|| {
		String::from("Priority.rs: Priority match has no wildcard default arm")
	})?;

	Ok((Lanes, Default_Lane))
}

/// Collect the `pub const <Name>: &str = "<wire>"` rows of `pub mod IPC`.
fn Parse_Vocabulary(Source:&str) -> Result<BTreeMap<String, String>, String> {

	let File = syn::parse_file(Source)
		.map_err(|Why| format!("Vocabulary.rs: {Why}"))?;

	let mut Out:BTreeMap<String, String> = BTreeMap::new();

	for Item in &File.items {
		let syn::Item::Mod(Module) = Item else {
			continue;
		};

		if Module.ident != "IPC" {
			continue;
		}

		let Some((_, Items)) = &Module.content else {
			continue;
		};

		for Item in Items {
			let syn::Item::Const(Constant) = Item else {
				continue;
			};

			if let Some(Wire) = Str_Lit(&Constant.expr) {
				Out.insert(Constant.ident.to_string(), Wire);
			}
		}
	}

	if Out.is_empty() {
		return Err(String::from(
			"Vocabulary.rs: pub mod IPC has no wire constants",
		));
	}

	Ok(Out)
}

/// Parse the compact `pub const ROWS: &[Row::Struct] = &[...]` table.
fn Parse_Source_Rows(
	Source:&str,

	Label:&str,
) -> Result<Vec<Source_Row>, String> {

	let File =
		syn::parse_file(Source).map_err(|Why| format!("{Label}: {Why}"))?;

	for Item in &File.items {
		let Expression = match Item {
			syn::Item::Const(Constant) if Constant.ident == "ROWS" => {
				&Constant.expr
			},

			syn::Item::Static(Value) if Value.ident == "ROWS" => &Value.expr,

			_ => continue,
		};

		let Array = Array_Of(Expression)
			.map_err(|Why| format!("{Label}: ROWS: {Why}"))?;

		let mut Rows:Vec<Source_Row> = Vec::new();

		for (Index, Each) in Array.elems.iter().enumerate() {
			let syn::Expr::Struct(Structure) = Each else {
				return Err(format!(
					"{Label}: ROWS[{Index}] is not a struct literal"
				));
			};

			let mut Channel:Option<String> = None;

			let mut Args:Option<Vec<Source_Arg>> = None;

			let mut Result_Layout:Option<String> = None;

			let mut Target:Option<String> = None;

			let mut Capability:Option<String> = None;

			let mut Context:Option<String> = None;

			let mut Contract:Option<String> = None;

			for Field in &Structure.fields {
				let syn::Member::Named(Key) = &Field.member else {
					continue;
				};

				match Key.to_string().as_str() {
					"channel" => Channel = Path_Last_Ident(&Field.expr),

					"args" => {
						Args =
							Some(Parse_Args(&Field.expr).map_err(|Why| {
								format!("{Label}: ROWS[{Index}].args: {Why}")
							})?);
					},

					"result_layout" => Result_Layout = Str_Lit(&Field.expr),

					"target" => Target = Str_Lit(&Field.expr),

					"capability" => Capability = Str_Lit(&Field.expr),

					"context" => Context = Path_Last_Ident(&Field.expr),

					"contract" => Contract = Call_Last_Ident(&Field.expr),

					_ => {},
				}
			}

			let Missing = |Field:&str| {
				format!("{Label}: ROWS[{Index}] is missing `{Field}`")
			};

			Rows.push(Source_Row {
				Channel:Channel.ok_or_else(|| Missing("channel"))?,

				Args:Args.ok_or_else(|| Missing("args"))?,

				Result_Layout:Result_Layout
					.ok_or_else(|| Missing("result_layout"))?,

				Target:Target.ok_or_else(|| Missing("target"))?,

				Capability:Capability.ok_or_else(|| Missing("capability"))?,

				Context,

				Contract,
			});
		}

		return Ok(Rows);
	}

	Err(format!("{Label}: ROWS table not found"))
}

/// Parse one `args: &[ArgSpec::Struct { ... }, ...]` list.
fn Parse_Args(Expression:&syn::Expr) -> Result<Vec<Source_Arg>, String> {

	let Array = Array_Of(Expression)?;

	let mut Out:Vec<Source_Arg> = Vec::new();

	for Each in &Array.elems {
		let syn::Expr::Struct(Structure) = Each else {
			return Err(String::from("argument is not a struct literal"));
		};

		let mut Name:Option<String> = None;

		let mut Source:Option<String> = None;

		let mut Kind:Option<String> = None;

		let mut Required:Option<bool> = None;

		for Field in &Structure.fields {
			let syn::Member::Named(Key) = &Field.member else {
				continue;
			};

			match Key.to_string().as_str() {
				"name" => Name = Str_Lit(&Field.expr),

				"source" => Source = Some(Parse_Arg_Source(&Field.expr)?),

				"kind" => Kind = Path_Last_Ident(&Field.expr),

				"required" => Required = Bool_Lit(&Field.expr),

				_ => {},
			}
		}

		Out.push(Source_Arg {
			Name:Name
				.ok_or_else(|| String::from("argument is missing `name`"))?,

			Source:Source
				.ok_or_else(|| String::from("argument is missing `source`"))?,

			Kind:Kind
				.ok_or_else(|| String::from("argument is missing `kind`"))?,

			Required:Required.ok_or_else(|| {
				String::from("argument is missing `required`")
			})?,
		});
	}

	Ok(Out)
}

/// Render one `ArgSource::Enum` expression canonically.
fn Parse_Arg_Source(Expression:&syn::Expr) -> Result<String, String> {

	match Expression {
		syn::Expr::Call(Call) => {
			let Some(Name) = Path_Last_Ident(&Call.func) else {
				return Err(String::from("argument source call has no callee"));
			};

			let Some(First) = Call.args.first() else {
				return Err(format!("argument source `{Name}` has no value"));
			};

			match Name.as_str() {
				"Positional" => {
					let Index = Lit_Usize(First).ok_or_else(|| {
						String::from("Positional needs an integer")
					})?;

					Ok(format!("Positional({Index})"))
				},

				"Named" => {
					let Key = Str_Lit(First).ok_or_else(|| {
						String::from("Named needs a string literal")
					})?;

					Ok(format!("Named({Key:?})"))
				},

				Other => Err(format!("unknown argument source `{Other}`")),
			}
		},

		syn::Expr::Struct(Structure) => {
			let mut Index:Option<usize> = None;

			let mut Key:Option<String> = None;

			for Field in &Structure.fields {
				let syn::Member::Named(Name) = &Field.member else {
					continue;
				};

				match Name.to_string().as_str() {
					"index" => Index = Lit_Usize(&Field.expr),

					"key" => Key = Str_Lit(&Field.expr),

					_ => {},
				}
			}

			let Index = Index.ok_or_else(|| {
				String::from("Field source is missing `index`")
			})?;

			let Key = Key
				.ok_or_else(|| String::from("Field source is missing `key`"))?;

			Ok(format!("Field {{ index:{Index}, key:{Key:?} }}"))
		},

		_ => Err(String::from("unsupported argument source expression")),
	}
}

/// Derive one table's typed rows and its invariant checks.
fn Derive_Table(
	Name:&str,

	Kind:Table_Kind,

	Sources:&[Source_Row],

	Facts:&Table_Facts<'_>,
) -> Result<(Table, Vec<crate::Tools::Derive::CheckRow>), String> {

	let mut Rows:Vec<Row> = Vec::new();

	let mut Checks:Vec<crate::Tools::Derive::CheckRow> = Vec::new();

	let Feature_Gate = match Kind {
		Table_Kind::File => "ReactorCommands",

		Table_Kind::Domain => "ReactorDomainCommands",
	};

	let mut Unknown_Channels:Vec<String> = Vec::new();

	let mut Capability_Drift:Vec<String> = Vec::new();

	let mut Missing_Vocabulary:Vec<String> = Vec::new();

	let mut Bad_Args:Vec<String> = Vec::new();

	let mut Bad_Routing:Vec<String> = Vec::new();

	let mut Duplicate_Channels:Vec<String> = Vec::new();

	let mut Seen_Channels:BTreeSet<String> = BTreeSet::new();

	let mut Seen_Wires:BTreeSet<String> = BTreeSet::new();

	let mut Out_Of_Order:Vec<String> = Vec::new();

	let mut Previous_Wire:Option<String> = None;

	for Source in Sources {
		let Some(Wire) = Facts.Channel_Wires.get(&Source.Channel).cloned()

		else {
			Unknown_Channels.push(Source.Channel.clone());

			continue;
		};

		let Lane = Facts
			.Lanes
			.get(&Source.Channel)
			.cloned()
			.unwrap_or_else(|| Facts.Default_Lane.to_string());

		let Policy_Capability =
			Expected_Capability(Kind, &Source.Channel, &Wire);

		if Source.Capability != Policy_Capability {
			Capability_Drift.push(format!(
				"{Wire}: authored `{}` != policy `{Policy_Capability}`",

				Source.Capability
			));
		}

		if !Facts.Vocabulary_By_Wire.contains_key(&Wire) {
			Missing_Vocabulary.push(Wire.clone());
		}

		if !Seen_Channels.insert(Source.Channel.clone()) {
			Duplicate_Channels.push(Source.Channel.clone());
		}

		if !Seen_Wires.insert(Wire.clone()) {
			Out_Of_Order.push(format!("duplicate wire {Wire}"));
		}

		if let Some(Previous) = &Previous_Wire {
			if Previous.as_str() >= Wire.as_str() {
				Out_Of_Order.push(format!(
					"{Previous} then {Wire} is not strictly ascending"
				));
			}
		}

		Previous_Wire = Some(Wire.clone());

		if let Some(Why) = Args_Problem(&Source.Args) {
			Bad_Args.push(format!("{Wire}: {Why}"));
		}

		let (Context, Contract) = match Kind {
			Table_Kind::File => {
				if Source.Context.is_some() || Source.Contract.is_some() {
					Bad_Routing.push(format!(
						"{Wire}: the file table declares no context or contract"
					));
				}

				(String::new(), String::new())
			},

			Table_Kind::Domain => {
				let Context = Source.Context.clone().unwrap_or_default();

				let Contract = Source.Contract.clone().unwrap_or_default();

				if ![
					"Detached",

					"Runtime",

					"ApplicationHandle",

					"RuntimeAndHandle",
				]
				.contains(&Context.as_str())

				{
					Bad_Routing
						.push(format!("{Wire}: unknown context `{Context}`"));
				}

				if !["Request", "ReadOnlyRequest", "Event", "Notification"]
					.contains(&Contract.as_str())

				{
					Bad_Routing
						.push(format!("{Wire}: unknown contract `{Contract}`"));
				}

				(Context, Contract)
			},
		};

		if Source.Target.is_empty() || Source.Result_Layout.is_empty() {
			Bad_Routing.push(format!(
				"{Wire}: target and result_layout must be non-empty"
			));
		}

		Rows.push(Row {
			Wire:Wire.clone(),

			Channel:Source.Channel.clone(),

			Lane,

			Capability:Source.Capability.clone(),

			Target:Source.Target.clone(),

			Result:String::from("JSON"),

			Result_Layout:Source.Result_Layout.clone(),

			Cancel:String::from("None"),

			Feature_Gate:Feature_Gate.to_string(),

			Fallback:String::from("Legacy"),

			Context,

			Contract,

			Args:Source
				.Args
				.iter()
				.map(|Each| {
					Argument {
						Name:Each.Name.clone(),

						Source:Each.Source.clone(),

						Kind:Each.Kind.clone(),

						Required:Each.Required,
					}
				})
				.collect(),
		});
	}

	Push_Check(
		&mut Checks,

		Name,

		"Channels",

		&Unknown_Channels,

		format!(
			"{} row(s) reference a channel present in Common::IPC::Channel",

			Rows.len()
		),
	);

	Push_Check(
		&mut Checks,

		Name,

		"Vocabulary",

		&Missing_Vocabulary,

		format!(
			"{} derived wire(s) have a Store::Foundation::Vocabulary::IPC constant",

			Rows.len()
		),
	);

	Push_Check(
		&mut Checks,

		Name,

		"Capabilities",

		&Capability_Drift,

		format!(
			"{} authored capability id(s) follow the {Feature_Gate} naming policy",

			Rows.len()
		),
	);

	Push_Check(
		&mut Checks,

		Name,

		"Order",

		&Out_Of_Order,

		format!("{} wire(s) are strictly ascending and unique", Rows.len()),
	);

	Push_Check(
		&mut Checks,

		Name,

		"UniqueChannels",

		&Duplicate_Channels,

		format!("{} channel(s) are declared at most once", Rows.len()),
	);

	Push_Check(
		&mut Checks,

		Name,

		"Args",

		&Bad_Args,

		format!(
			"{} row(s) declare structurally valid argument specs",

			Rows.len()
		),
	);

	Push_Check(
		&mut Checks,

		Name,

		"Routing",

		&Bad_Routing,

		format!(
			"{} row(s) carry non-empty metadata and closed-vocabulary routing policy",

			Rows.len()
		),
	);

	Ok((Table { Name:Name.to_string(), Row_Count:Rows.len(), Rows }, Checks))
}

/// Record one pass/error check row for a table invariant.
fn Push_Check(
	Checks:&mut Vec<crate::Tools::Derive::CheckRow>,

	Table:&str,

	Invariant:&str,

	Violations:&[String],

	Pass_Detail:String,
) {

	let Check = format!("{Table}.{Invariant}");

	if Violations.is_empty() {
		Checks.push(crate::Tools::Derive::CheckRow {
			Check,
			Detail:Pass_Detail,
			Level:String::from("pass"),
		});

		return;
	}

	Checks.push(crate::Tools::Derive::CheckRow {
		Check,
		Detail:Violations.join("; "),
		Level:String::from("error"),
	});
}

/// The canonical capability id for one channel and derived wire.
fn Expected_Capability(Kind:Table_Kind, Channel:&str, Wire:&str) -> String {

	if Kind == Table_Kind::File {
		match Channel {
			"FileCloneFile" => return String::from("file.clone"),

			"FileReadFile" => return String::from("file.read"),

			"FileWriteFile" => return String::from("file.write"),

			_ => {},
		}
	}

	Wire.replace(':', ".")
}

/// Structural argument-shape problem, or `None` when the specs are valid.
fn Args_Problem(Args:&[Source_Arg]) -> Option<String> {

	let mut Optional_Seen = false;

	let mut Names:BTreeSet<&str> = BTreeSet::new();

	for (Index, Argument) in Args.iter().enumerate() {
		if Argument.Name.is_empty() {
			return Some(format!("argument {Index} has an empty name"));
		}

		if !Names.insert(Argument.Name.as_str()) {
			return Some(format!(
				"duplicate argument name `{}`",

				Argument.Name
			));
		}

		if Argument.Kind.is_empty() {
			return Some(format!(
				"argument `{}` has an empty kind",

				Argument.Name
			));
		}

		if Argument.Source.starts_with("Positional(") {
			let Expected = format!("Positional({Index})");

			if Argument.Source != Expected {
				return Some(format!(
					"argument `{}` is {} where {Expected} is required",

					Argument.Name, Argument.Source
				));
			}
		} else if Argument.Source.starts_with("Field {") {
			let Expected = format!("Field {{ index:{Index},");

			if !Argument.Source.starts_with(&Expected) {
				return Some(format!(
					"argument `{}` field source {} is not at its own index",

					Argument.Name, Argument.Source
				));
			}
		} else if Argument.Source.starts_with("Named(") {
			if Argument.Source.len() <= "Named(\"\")".len() {
				return Some(format!(
					"argument `{}` has an empty named key",

					Argument.Name
				));
			}
		} else {
			return Some(format!(
				"argument `{}` has unsupported source {}",

				Argument.Name, Argument.Source
			));
		}

		if Argument.Required {
			if Optional_Seen {
				return Some(format!(
					"required argument `{}` follows an optional argument",

					Argument.Name
				));
			}
		} else {
			Optional_Seen = true;
		}
	}

	None
}

/// Unwrap `&` references.
fn Unwrap_Reference(Expression:&syn::Expr) -> &syn::Expr {

	match Expression {
		syn::Expr::Reference(Value) => Unwrap_Reference(&Value.expr),

		_ => Expression,
	}
}

/// Unwrap a reference and require an array expression.
fn Array_Of(Expression:&syn::Expr) -> Result<&syn::ExprArray, String> {

	match Unwrap_Reference(Expression) {
		syn::Expr::Array(Array) => Ok(Array),

		_ => Err(String::from("expected an array expression")),
	}
}

/// String literal value of an expression.
fn Str_Lit(Expression:&syn::Expr) -> Option<String> {

	match Expression {
		syn::Expr::Lit(Literal) => {
			match &Literal.lit {
				syn::Lit::Str(Text) => Some(Text.value()),

				_ => None,
			}
		},

		_ => None,
	}
}

/// Boolean literal value of an expression.
fn Bool_Lit(Expression:&syn::Expr) -> Option<bool> {

	match Expression {
		syn::Expr::Lit(Literal) => {
			match &Literal.lit {
				syn::Lit::Bool(Value) => Some(Value.value),

				_ => None,
			}
		},

		_ => None,
	}
}

/// Integer literal value of an expression.
fn Lit_Usize(Expression:&syn::Expr) -> Option<usize> {

	match Expression {
		syn::Expr::Lit(Literal) => {
			match &Literal.lit {
				syn::Lit::Int(Value) => Value.base10_parse::<usize>().ok(),

				_ => None,
			}
		},

		_ => None,
	}
}

/// Last path segment identifier of a path expression.
fn Path_Last_Ident(Expression:&syn::Expr) -> Option<String> {

	match Unwrap_Reference(Expression) {
		syn::Expr::Path(Path) => {
			Path.path.segments.last().map(|Segment| Segment.ident.to_string())
		},

		_ => None,
	}
}

/// Last path segment identifier of a call's callee (for example
/// `Contract::Request()` → `Request`).
fn Call_Last_Ident(Expression:&syn::Expr) -> Option<String> {

	match Expression {
		syn::Expr::Call(Call) => Path_Last_Ident(&Call.func),

		_ => None,
	}
}

/// Last path segment identifier of a path-bodied match arm.
fn Expr_Last_Ident(Expression:&syn::Expr) -> Option<String> {

	match Expression {
		syn::Expr::Path(Path) => {
			Path.path.segments.last().map(|Segment| Segment.ident.to_string())
		},

		syn::Expr::Paren(Paren) => Expr_Last_Ident(&Paren.expr),

		_ => None,
	}
}

/// Every variant named by one match pattern (or-patterns flattened; wildcards
/// yield no names).
fn Pattern_Names(Pattern:&syn::Pat) -> Vec<String> {

	match Pattern {
		syn::Pat::Ident(Each) => vec![Each.ident.to_string()],

		syn::Pat::Path(Each) => {
			Each.path
				.segments
				.last()
				.map(|Segment| Segment.ident.to_string())
				.into_iter()
				.collect()
		},

		syn::Pat::Or(Each) => {
			Each.cases.iter().flat_map(Pattern_Names).collect()
		},

		syn::Pat::Paren(Each) => Pattern_Names(&Each.pat),

		_ => Vec::new(),
	}
}
