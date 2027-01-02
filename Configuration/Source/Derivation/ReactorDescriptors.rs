//! # Derivation::ReactorDescriptors: derive and validate the Reactor descriptor tables
//!
//! ## Contract
//!
//! - `Domain` is a `Hosted::Derivation::Domain` over the canonical authored
//!   sources: `Common::IPC::Channel`'s `DefineChannels!` table and `Priority`
//!   match (`Channel.rs`, `Priority/Priority.rs`), the compact
//!   `FileRows::ROWS` / `DomainRows::ROWS` policy tables of the canonical
//!   `IPC::CommandDescriptor` owner, and the canonical routing projection
//!   sources of Mountain `IPC::ReactorSchema` (`Canonical`, `Projection`,
//!   `VSCodeDts`, `VSCodeAPI`, `EffectClaim`, `Reverse`). The fingerprint
//!   input list also covers the Store vocabulary tree.
//! - `Derive` parses those sources with `syn` (never pattern-matching source
//!   text) and projects the inventory columns the Mountain compile-time
//!   expansion produces: `wire` from `channel.AsStr()`, `lane` from
//!   `channel.Priority()`, and the fixed `result`/`cancel`/`feature_gate`/
//!   `fallback` columns.
//! - `Output` is the typed inventory (`Tables` → `Rows` → `Args`) plus one
//!   `CheckRow` per retained invariant and a `Problems` list mirroring every
//!   error row. Table invariants are delegated to the single canonical
//!   `Common::IPC::Descriptor::Validate` owner (one `IPC::Descriptor.Validate`
//!   check); and `CanonicalProjection`
//!   proves the routing schema sources project canonical generated
//!   `SurfaceDescriptor` rows through the single `From_SurfaceDescriptor` owner
//!   (dts, effect and reverse collectors call the projection and construct no
//!   descriptor literal or duplicate embedded dts table; `VSCodeAPI` enriches
//!   with typed signatures; `Canonical::Compile` registers dts before
//!   enrichment, effect before RPC and reverse last).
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
//! - This domain projects the derived inventory and delegates table invariant
//!   validation to `Common::IPC::Descriptor::Validate`; handler behavior and
//!   argument decoding stay with the Mountain handlers, decoders and
//!   behavioural tests.
//! - The authored command rows are projected into the inventory; their table
//!   invariants are owned and checked by `Common::IPC::Descriptor::Validate`
//!   rather than duplicated here.
//! - Sources are read as authored Rust; a source that does not parse is a typed
//!   `Error::Fn` refusal, never a silent zero-row success.
//! - The projection check is structural wiring validation over the authored
//!   ReactorSchema sources; row equality with the canonical generated rows is
//!   enforced by the Mountain `ReactorSchema::Test::ProjectionConsistency`
//!   contract, and the canonical rows themselves are certified by the
//!   CodegenTransport provenance gate.

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use Hosted::Derivation::{
	Certificate,
	Context,
	Domain as Derivation_Domain,
	Error,
	Fingerprint,
	Severity,
};

/// Stable domain id.
pub const Domain_ID: &str = "Maintain.ReactorDescriptors";

/// Semantic version of the derivation output; bump when the derived inventory
/// or check set can change.
pub const Domain_Version: &str = "2";

/// Provenance generator name.
pub const Generator: &str = "Maintain ReactorDescriptors";

/// Regeneration/verification command recorded in the certificate.
pub const Regen_Command: &str = "cargo run -q -p Maintain -- Gate";

/// Canonical repository-relative inputs, in fingerprint order.
pub const Inputs: &[&str] = &[
	"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",
	"Element/Common/Configuration/Source/Workbench/IPC/Channel/Priority/Priority.rs",
	"Substrate/Store/Source/Foundation/Vocabulary",
	"Element/Mountain/Configuration/Source/IPC/CommandDescriptor/FileRows.rs",
	"Element/Mountain/Configuration/Source/IPC/CommandDescriptor/DomainRows.rs",
	"Element/Mountain/Configuration/Source/IPC/ReactorSchema/Canonical.rs",
	"Element/Mountain/Configuration/Source/IPC/ReactorSchema/Projection.rs",
	"Element/Mountain/Configuration/Source/IPC/ReactorSchema/VSCodeDts.rs",
	"Element/Mountain/Configuration/Source/IPC/ReactorSchema/VSCodeAPI.rs",
	"Element/Mountain/Configuration/Source/IPC/ReactorSchema/EffectClaim.rs",
	"Element/Mountain/Configuration/Source/IPC/ReactorSchema/Reverse.rs",
];

/// Input of the Reactor descriptor derivation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Input {
	/// The Land root.
	pub Root: PathBuf,
}

impl Input {
	/// Construct the input for a repository root.
	pub fn New(Root: PathBuf) -> Self { Input { Root } }
}

/// One derived argument row.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Argument {
	/// Human-facing argument name.
	pub Name: String,

	/// Canonical source spelling (`Positional(0)`, `Named("x")` or
	/// `Field { index:1, key:"recursive" }`).
	pub Source: String,

	/// Declared argument kind (`Path`, `String`, `JSON`, `Bool`, `Number`,
	/// `Content`).
	pub Kind: String,

	/// Whether a missing argument is an error.
	pub Required: bool,
}

/// One derived descriptor row: the metadata the Mountain compile-time
/// expansion must produce for one authored `Rows::ROWS` row.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Row {
	/// Derived wire method string (`channel.AsStr()`).
	pub Wire: String,

	/// Common channel variant name.
	pub Channel: String,

	/// Derived scheduler lane (`channel.Priority()`).
	pub Lane: String,

	/// Authored capability id, checked against the naming policy.
	pub Capability: String,

	/// Authored handler or router target.
	pub Target: String,

	/// Fixed result encoding (`JSON`).
	pub Result: String,

	/// Authored human-readable result layout.
	pub Result_Layout: String,

	/// Fixed cancellation policy (`None`).
	pub Cancel: String,

	/// Fixed feature gate (`ReactorCommands` or `ReactorDomainCommands`).
	pub Feature_Gate: String,

	/// Fixed fallback policy (`Legacy`).
	pub Fallback: String,

	/// Authored runtime context name.
	pub Context: String,

	/// Authored routing contract name.
	pub Contract: String,

	/// Authored argument specs.
	pub Args: Vec<Argument>,
}

/// One derived descriptor table.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Table {
	/// Table name (`ReactorCommands` or `ReactorDomainCommands`).
	pub Name: String,

	/// Number of derived rows.
	pub Row_Count: usize,

	/// Derived rows in authored order.
	pub Rows: Vec<Row>,
}

/// Typed output of the Reactor descriptor derivation.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Output {
	/// Derived file table first, then the derived domain table.
	pub Tables: Vec<Table>,

	/// One check row per table invariant; `Level` is `pass` or `error`.
	pub Checks: Vec<::Generator::Validate::CheckRow>,

	/// Every error row's message, in check order.
	pub Problems: Vec<String>,
}

/// The Reactor descriptor derivation domain.
pub struct Domain;

impl Derivation_Domain for Domain {
	type Input = Input;

	type Output = Output;

	const ID: &'static str = Domain_ID;

	const VERSION: &'static str = Domain_Version;

	fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error> {
		use Hosted::Derivation::Incremental::Part;

		let mut Parts: Vec<Part> = Vec::with_capacity(Inputs.len() + 2);

		Parts.push(Part::Text(Self::ID));

		Parts.push(Part::Text(Self::VERSION));

		for Relative in Inputs {
			let Full = Input.Root.join(Relative);

			if Full.is_dir() {
				let (SHA256, Bytes) = Hosted::Digest::Tree::Directory(&Full)
					.map_err(|Why| {
						Error::Input(Self::ID, format!("{Relative}: {Why}"))
					})?;

				Parts.push(Part::Text(*Relative));

				Parts.push(Part::Text(&SHA256));

				Parts.push(Part::U64(Bytes));
			} else {
				Parts.push(Part::Labeled(*Relative, Full));
			}
		}

		Hosted::Derivation::Incremental::Fingerprint_Of(
			Self::ID,
			Self::VERSION,
			&Input.Root.to_string_lossy(),
			&Parts,
		)
	}

	fn Derive(
		Input: &Self::Input,

		Context: &Context<'_>,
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

	fn Encode(Output: &Self::Output) -> Option<Vec<u8>> {
		serde_json::to_vec(Output).ok()
	}

	fn Decode(Bytes: &[u8]) -> Option<Self::Output> {
		serde_json::from_slice(Bytes).ok()
	}

	fn Provenance(
		_Input: &Self::Input,

		Output: &Self::Output,

		Certificate: &mut Certificate,
	) {
		Stamp(Output, Certificate);
	}
}

/// Fill the canonical provenance fields of one Reactor descriptor certificate.
pub fn Stamp(Output: &Output, Certificate: &mut Certificate) {
	let Count = |Level: &str| {
		Output.Checks.iter().filter(|Each| Each.Level == Level).count()
	};

	let Errors = Count("error");

	let Warnings = Count("warning");

	let Rows: usize = Output.Tables.iter().map(|Each| Each.Row_Count).sum();

	Certificate.Generator = Generator.to_string();

	Certificate.Regen = Regen_Command.to_string();

	Certificate.Policy = String::from("DirectiveOnly");

	Certificate.Invariants = vec![Hosted::Certificate::Invariant {
		ID: String::from("ReactorDescriptors"),

		Ok: Errors == 0,

		Detail: format!(
			"tables={} rows={Rows} errors={Errors} warnings={Warnings} pass={}",
			Output.Tables.len(),
			Count("pass")
		),
	}];

	let mut Metadata = BBTreeMap::new();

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
	Variant: String,

	Wire: String,
}

impl syn::parse::Parse for Channel_Entry {
	fn parse(Input: syn::parse::ParseStream<'_>) -> syn::Result<Self> {
		let Variant: syn::Ident = Input.parse()?;

		Input.parse::<syn::Token![=>]>()?;

		let Wire: syn::LitStr = Input.parse()?;

		Ok(Channel_Entry { Variant: Variant.to_string(), Wire: Wire.value() })
	}
}

/// One authored argument parsed from `Rows.rs`.
struct Source_Argument {
	Name: String,

	Source: String,

	Kind: String,

	Required: bool,
}

/// One authored row parsed from `Rows.rs`.
struct Source_Row {
	Channel: String,

	Args: Vec<Source_Argument>,

	Result_Layout: String,

	Target: String,

	Capability: String,

	Context: Option<String>,

	Contract: Option<String>,
}

/// Derive both tables and their checks from the repository root.
///
/// # Errors
///
/// Returns a refusal when a canonical input cannot be read or parsed or when a
/// row references a channel absent from the Common table.
pub fn Derive_All(Root: &Path) -> Result<Output, String> {
	let Channel_Source =
		crate::CommandWire::Facts::Read_Input(Root, Inputs[0])?;

	let Priority_Source =
		crate::CommandWire::Facts::Read_Input(Root, Inputs[1])?;

	let File_Source = crate::CommandWire::Facts::Read_Input(Root, Inputs[3])?;

	let Domain_Source = crate::CommandWire::Facts::Read_Input(Root, Inputs[4])?;

	let Canonical_Source =
		crate::CommandWire::Facts::Read_Input(Root, Inputs[5])?;

	let Projection_Source =
		crate::CommandWire::Facts::Read_Input(Root, Inputs[6])?;

	let Dts_Source = crate::CommandWire::Facts::Read_Input(Root, Inputs[7])?;

	let API_Source = crate::CommandWire::Facts::Read_Input(Root, Inputs[8])?;

	let Effect_Source = crate::CommandWire::Facts::Read_Input(Root, Inputs[9])?;

	let Reverse_Source =
		crate::CommandWire::Facts::Read_Input(Root, Inputs[10])?;

	let Channels: Vec<Channel_Entry> = Parse_Channels(&Channel_Source)?;

	let mut Channel_Wires: BBTreeMap<String, String> = BBTreeMap::new();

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

	let File_Rows =
		Parse_Source_Rows(&File_Source, "CommandDescriptor/FileRows.rs")?;

	let Domain_Rows =
		Parse_Source_Rows(&Domain_Source, "CommandDescriptor/DomainRows.rs")?;

	let Facts = Table_Facts {
		Channel_Wires: &Channel_Wires,

		Lanes: &Lanes,

		Default_Lane: &Default_Lane,

	};

	let (File_Table, File_Checks) =
		Derive_Table("ReactorCommands", Table_Kind::File, &File_Rows, &Facts)?;

	let (Domain_Table, Domain_Checks) = Derive_Table(
		"ReactorDomainCommands",
		Table_Kind::Domain,
		&Domain_Rows,
		&Facts,
	)?;

	let mut Checks: Vec<::Generator::Validate::CheckRow> =
		File_Checks.into_iter().chain(Domain_Checks).collect();

	let Descriptor_Findings = Common::IPC::Descriptor::Validate::Fn();

	crate::CommandWire::Compute::Push_Check(
		&mut Checks,
		"IPC::Descriptor",
		"Validate",
		&Descriptor_Findings,
		format!(
			"{} canonical IPC descriptor row(s) validate",
			Common::IPC::Descriptor::Table::Rows().len()
		),
	);

	let Projection_Violations = Projection_Problems(
		&Canonical_Source,
		&Projection_Source,
		&Dts_Source,
		&API_Source,
		&Effect_Source,
		&Reverse_Source,
	);

	crate::CommandWire::Compute::Push_Check(
		&mut Checks,
		"ReactorSchema",
		"CanonicalProjection",
		&Projection_Violations,
		String::from(
			"routing schema sources project canonical SurfaceDescriptor rows through the single From_SurfaceDescriptor owner",
		),
	);

	let Problems: Vec<String> = Checks
		.iter()
		.filter(|Each| Each.Level == "error")
		.map(|Each| format!("{}: {}", Each.Check, Each.Detail))
		.collect();

	Ok(Output { Tables: vec![File_Table, Domain_Table], Checks, Problems })
}

/// Canonical facts parsed once and shared by both table derivations.
struct Table_Facts<'a> {
	Channel_Wires: &'a BBTreeMap<String, String>,

	Lanes: &'a BBTreeMap<String, String>,

	Default_Lane: &'a str,

}

/// Structural scan of one authored routing projection source.
#[derive(Default)]
struct Source_Scan {
	Calls: Vec<String>,

	Paths: Vec<String>,

	Functions: Vec<String>,

	Descriptor_Literals: usize,
}

impl<'ast> syn::visit::Visit<'ast> for Source_Scan {
	fn visit_item_fn(&mut self, Node: &'ast syn::ItemFn) {
		self.Functions.push(Node.sig.ident.to_string());

		syn::visit::visit_item_fn(self, Node);
	}

	fn visit_expr_call(&mut self, Node: &'ast syn::ExprCall) {
		if let syn::Expr::Path(Path) = &*Node.func {
			self.Calls.push(Path_Text(&Path.path));
		}

		syn::visit::visit_expr_call(self, Node);
	}

	fn visit_expr_method_call(&mut self, Node: &'ast syn::ExprMethodCall) {
		self.Calls.push(Node.method.to_string());

		syn::visit::visit_expr_method_call(self, Node);
	}

	fn visit_path(&mut self, Node: &'ast syn::Path) {
		self.Paths.push(Path_Text(Node));

		syn::visit::visit_path(self, Node);
	}

	fn visit_expr_struct(&mut self, Node: &'ast syn::ExprStruct) {
		if Path_Last(&Path_Text(&Node.path)) == "Descriptor" {
			self.Descriptor_Literals += 1;
		}

		syn::visit::visit_expr_struct(self, Node);
	}
}

/// Dotted path text of one parsed path.
fn Path_Text(Path: &syn::Path) -> String {
	Path.segments
		.iter()
		.map(|Segment| Segment.ident.to_string())
		.collect::<Vec<_>>()
		.join("::")
}

/// Last segment of one dotted path text.
fn Path_Last(Path: &str) -> &str { Path.rsplit("::").next().unwrap_or(Path) }

/// Parse and scan one projection source.
fn Scan_Source(Label: &str, Source: &str) -> Result<Source_Scan, String> {
	let File =
		syn::parse_file(Source).map_err(|Why| format!("{Label}: {Why}"))?;

	let mut Scan = Source_Scan::default();

	syn::visit::Visit::visit_file(&mut Scan, &File);

	Ok(Scan)
}

/// Require one projected collector to call the single projection owner.
fn Require_Projection(
	Scan: &Source_Scan,

	Label: &str,

	Problems: &mut Vec<String>,
) {
	if !Scan.Calls.iter().any(|Call| {
		Call == "From_SurfaceDescriptor"
			|| Call.ends_with("::From_SurfaceDescriptor")
	}) {
		Problems.push(format!(
			"{Label}: does not call Projection::From_SurfaceDescriptor"
		));
	}

	if Scan.Descriptor_Literals > 0 {
		Problems.push(format!(
			"{Label}: constructs routing descriptors outside the single projection owner"
		));
	}
}

/// Refuse a duplicate fact table path in a projected collector.
fn Reject_Path(
	Scan: &Source_Scan,

	Label: &str,

	Name: &str,

	Problems: &mut Vec<String>,
) {
	if Scan.Paths.iter().any(|Path| Path_Last(Path) == Name) {
		Problems.push(format!(
			"{Label}: reads duplicate `{Name}` rows instead of canonical SurfaceDescriptor rows"
		));
	}
}

/// Violations of the canonical routing projection wiring contract.
fn Projection_Problems(
	Canonical_Source: &str,

	Projection_Source: &str,

	Dts_Source: &str,

	API_Source: &str,

	Effect_Source: &str,

	Reverse_Source: &str,
) -> Vec<String> {
	let mut Problems: Vec<String> = Vec::new();

	let Projection =
		Scan_Source("ReactorSchema/Projection.rs", Projection_Source);

	let Canonical = Scan_Source("ReactorSchema/Canonical.rs", Canonical_Source);

	let Dts = Scan_Source("ReactorSchema/VSCodeDts.rs", Dts_Source);

	let API = Scan_Source("ReactorSchema/VSCodeAPI.rs", API_Source);

	let Effect = Scan_Source("ReactorSchema/EffectClaim.rs", Effect_Source);

	let Reverse = Scan_Source("ReactorSchema/Reverse.rs", Reverse_Source);

	match &Projection {
		Ok(Scan) => {
			if !Scan
				.Functions
				.iter()
				.any(|Name| Name == "From_SurfaceDescriptor")
			{
				Problems.push(String::from(
					"Projection.rs: missing From_SurfaceDescriptor projection owner",
				));
			}

			if Scan.Descriptor_Literals == 0 {
				Problems.push(String::from(
					"Projection.rs: constructs no routing descriptors",
				));
			}

			if !Scan
				.Paths
				.iter()
				.any(|Path| Path_Last(Path) == "SurfaceDescriptor")
			{
				Problems.push(String::from(
					"Projection.rs: does not take a canonical Common::Notice::SurfaceDescriptor row"
				));
			}

			for Family in ["ExtensionAPI", "Effect", "ExternalProtocol"] {
				if !Scan.Paths.iter().any(|Path| Path_Last(Path) == Family) {
					Problems.push(format!(
						"Projection.rs: missing canonical {Family} projection arm"
					));
				}
			}
		},

		Err(Why) => Problems.push(Why.clone()),
	}

	match &Dts {
		Ok(Scan) => {
			Require_Projection(Scan, "VSCodeDts.rs", &mut Problems);

			Reject_Path(
				Scan,
				"VSCodeDts.rs",
				"Generated_Fact_VSCodeDts",
				&mut Problems,
			);
		},

		Err(Why) => Problems.push(Why.clone()),
	}

	match &Effect {
		Ok(Scan) => Require_Projection(Scan, "EffectClaim.rs", &mut Problems),

		Err(Why) => Problems.push(Why.clone()),
	}

	match &Reverse {
		Ok(Scan) => Require_Projection(Scan, "Reverse.rs", &mut Problems),

		Err(Why) => Problems.push(Why.clone()),
	}

	match &API {
		Ok(Scan) => {
			if !Scan.Functions.iter().any(|Name| Name == "Enrich") {
				Problems.push(String::from(
					"VSCodeAPI.rs: missing Enrich signature enrichment owner",
				));
			}

			if !Scan.Calls.iter().any(|Call| Call == "get_mut") {
				Problems.push(String::from(
					"VSCodeAPI.rs: does not enrich an existing canonical projection entry",
				));
			}

			Reject_Path(
				Scan,
				"VSCodeAPI.rs",
				"Generated_Fact_VSCodeDts",
				&mut Problems,
			);
		},

		Err(Why) => Problems.push(Why.clone()),
	}

	match &Canonical {
		Ok(Scan) => {
			let Ordered = [
				"VSCodeDts::Collect",
				"VSCodeAPI::Enrich",
				"EffectClaim::Collect",
				"Reverse::Collect",
			];

			let mut Previous: Option<usize> = None;

			for Required in Ordered {
				let Position = Scan.Calls.iter().position(|Call| {
					Call == Required || Call.ends_with(&format!("::{Required}"))
				});

				match Position {
					Some(Index) => {
						if let Some(Before) = Previous {
							if Index <= Before {
								Problems.push(format!(
									"Canonical.rs: {Required} is registered out of order"
								));
							}
						}

						Previous = Some(Index);
					},

					None => {
						Problems.push(format!(
							"Canonical.rs: missing {Required} registration"
						))
					},
				}
			}
		},

		Err(Why) => Problems.push(Why.clone()),
	}

	Problems
}

/// Parse the `DefineChannels! { Variant => "wire", ... }` table.
fn Parse_Channels(Source: &str) -> Result<Vec<Channel_Entry>, String> {
	let File =
		syn::parse_file(Source).map_err(|Why| format!("Channel.rs: {Why}"))?;

	for Item in &File.items {
		let syn::Item::Macro(Invocation) = Item else {
			continue;
		};

		if !Invocation
			.mac
			.path
			.segments
			.last()
			.is_some_and(|Segment| Segment.ident == "DefineChannels")
		{
			continue;
		}

		return Ok(syn::parse::Parser::parse2(syn::punctuated::Punctuated::<
			Channel_Entry,

			syn::Token![,],

		>::parse_terminated, Invocation.mac.tokens.clone())
				.map_err(|Why| format!("DefineChannels!: {Why}"))?
			.into_iter()
			.map(|Each| Channel_Entry { Variant:Each.Variant, Wire:Each.Wire })
			.collect());
	}

	Err(String::from("Channel.rs: DefineChannels! table not found"))
}

/// Parse the `Priority` match into a variant → lane map and the wildcard
/// default lane.
fn Parse_Priority(
	Source: &str,
) -> Result<(BBTreeMap<String, String>, String), String> {
	let File =
		syn::parse_file(Source).map_err(|Why| format!("Priority.rs: {Why}"))?;

	let mut Lanes: BBTreeMap<String, String> = BBTreeMap::new();

	let mut Default_Lane: Option<String> = None;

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

			let mut Found: Option<&syn::ExprMatch> = None;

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

/// Parse the compact `pub const ROWS: &[Row::Struct] = &[...]` table.
fn Parse_Source_Rows(
	Source: &str,

	Label: &str,
) -> Result<Vec<Source_Row>, String> {
	let File =
		syn::parse_file(Source).map_err(|Why| format!("{Label}: {Why}"))?;

	for Item in &File.items {
		let Array = Array_Of(match Item {
			syn::Item::Const(Constant) if Constant.ident == "ROWS" => {
				&Constant.expr
			},

			syn::Item::Static(Value) if Value.ident == "ROWS" => &Value.expr,

			_ => continue,
		})
		.map_err(|Why| format!("{Label}: ROWS: {Why}"))?;

		let mut Rows: Vec<Source_Row> = Vec::new();

		for (Index, Each) in Array.elems.iter().enumerate() {
			let syn::Expr::Struct(Structure) = Each else {
				return Err(format!(
					"{Label}: ROWS[{Index}] is not a struct literal"
				));
			};

			let mut Channel: Option<String> = None;

			let mut Args: Option<Vec<Source_Argument>> = None;

			let mut Result_Layout: Option<String> = None;

			let mut Target: Option<String> = None;

			let mut Capability: Option<String> = None;

			let mut Context: Option<String> = None;

			let mut Contract: Option<String> = None;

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

			let Missing = |Field: &str| {
				format!("{Label}: ROWS[{Index}] is missing `{Field}`")
			};

			Rows.push(Source_Row {
				Channel: Channel.ok_or_else(|| Missing("channel"))?,

				Args: Args.ok_or_else(|| Missing("args"))?,

				Result_Layout: Result_Layout
					.ok_or_else(|| Missing("result_layout"))?,

				Target: Target.ok_or_else(|| Missing("target"))?,

				Capability: Capability.ok_or_else(|| Missing("capability"))?,

				Context,

				Contract,
			});
		}

		return Ok(Rows);
	}

	Err(format!("{Label}: ROWS table not found"))
}

/// Parse one `args: &[ArgSpec::ArgumentSpec { ... }, ...]` list.
fn Parse_Args(Expression: &syn::Expr) -> Result<Vec<Source_Argument>, String> {
	let Array = Array_Of(Expression)?;

	let mut Out: Vec<Source_Argument> = Vec::new();

	for Each in &Array.elems {
		let syn::Expr::Struct(Structure) = Each else {
			return Err(String::from("argument is not a struct literal"));
		};

		let mut Name: Option<String> = None;

		let mut Source: Option<String> = None;

		let mut Kind: Option<String> = None;

		let mut Required: Option<bool> = None;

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

		Out.push(Source_Argument {
			Name: Name
				.ok_or_else(|| String::from("argument is missing `name`"))?,

			Source: Source
				.ok_or_else(|| String::from("argument is missing `source`"))?,

			Kind: Kind
				.ok_or_else(|| String::from("argument is missing `kind`"))?,

			Required: Required.ok_or_else(|| {
				String::from("argument is missing `required`")
			})?,
		});
	}

	Ok(Out)
}

/// Render one `ArgSource::ArgumentSource` expression canonically.
fn Parse_Arg_Source(Expression: &syn::Expr) -> Result<String, String> {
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
			let mut Index: Option<usize> = None;

			let mut Key: Option<String> = None;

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
	Name: &str,

	Kind: Table_Kind,

	Sources: &[Source_Row],

	Facts: &Table_Facts<'_>,
) -> Result<(Table, Vec<::Generator::Validate::CheckRow>), String> {
	let mut Rows: Vec<Row> = Vec::new();

	let Feature_Gate = match Kind {
		Table_Kind::File => "ReactorCommands",

		Table_Kind::Domain => "ReactorDomainCommands",
	};

	for Source in Sources {
		let Some(Wire) = Facts.Channel_Wires.get(&Source.Channel).cloned() else {
			return Err(format!(
				"ReactorDescriptors: {Name}: row references unknown channel `{}`",
				Source.Channel
			));
		};

		let Lane = Facts
			.Lanes
			.get(&Source.Channel)
			.cloned()
			.unwrap_or_else(|| Facts.Default_Lane.to_string());

		Rows.push(Row {
			Wire,

			Channel: Source.Channel.clone(),

			Lane,

			Capability: Source.Capability.clone(),

			Target: Source.Target.clone(),

			Result: String::from("JSON"),

			Result_Layout: Source.Result_Layout.clone(),

			Cancel: String::from("None"),

			Feature_Gate: Feature_Gate.to_string(),

			Fallback: String::from("Legacy"),

			Context: Source.Context.clone().unwrap_or_default(),

			Contract: Source.Contract.clone().unwrap_or_default(),

			Args: Source
				.Args
				.iter()
				.map(|Each| Argument {
					Name: Each.Name.clone(),

					Source: Each.Source.clone(),

					Kind: Each.Kind.clone(),

					Required: Each.Required,
				})
				.collect(),
		});
	}

	Ok((Table { Name: Name.to_string(), Row_Count: Rows.len(), Rows }, Vec::new()))
}

/// Unwrap `&` references.
fn Unwrap_Reference(Expression: &syn::Expr) -> &syn::Expr {
	match Expression {
		syn::Expr::Reference(Value) => Unwrap_Reference(&Value.expr),

		_ => Expression,
	}
}

/// Unwrap a reference and require an array expression.
fn Array_Of(Expression: &syn::Expr) -> Result<&syn::ExprArray, String> {
	match Unwrap_Reference(Expression) {
		syn::Expr::Array(Array) => Ok(Array),

		_ => Err(String::from("expected an array expression")),
	}
}

/// String literal value of an expression.
fn Str_Lit(Expression: &syn::Expr) -> Option<String> {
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
fn Bool_Lit(Expression: &syn::Expr) -> Option<bool> {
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
fn Lit_Usize(Expression: &syn::Expr) -> Option<usize> {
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
fn Path_Last_Ident(Expression: &syn::Expr) -> Option<String> {
	match Unwrap_Reference(Expression) {
		syn::Expr::Path(Path) => {
			Path.path.segments.last().map(|Segment| Segment.ident.to_string())
		},

		_ => None,
	}
}

/// Last path segment identifier of a call's callee (for example
/// `Contract::Request()` → `Request`).
fn Call_Last_Ident(Expression: &syn::Expr) -> Option<String> {
	match Expression {
		syn::Expr::Call(Call) => Path_Last_Ident(&Call.func),

		_ => None,
	}
}

/// Last path segment identifier of a path-bodied match arm.
fn Expr_Last_Ident(Expression: &syn::Expr) -> Option<String> {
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
fn Pattern_Names(Pattern: &syn::Pat) -> Vec<String> {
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

#[cfg(test)]
mod Tests {
	use Common::IPC::Descriptor::{Binding, CommandArg, Kind, Route, Table, Validate};

	const Bad_Args: &[CommandArg] = &[CommandArg { Name: "", Source: "Positional(0)", Kind: "JSON", Required: true }];

	fn Base_Rows() -> Vec<Common::IPC::Descriptor::Row::Struct> { Table::Rows().to_vec() }

	#[test]
	fn Descriptor_Validate_Rejects_Duplicate_Wire_And_Event_Variant() {
		let mut Rows = Base_Rows();
		let Channels: Vec<usize> = Rows.iter().enumerate().filter(|(_, Each)| Each.Kind == Kind::Channel).map(|(Index, _)| Index).collect();
		Rows[Channels[1]].Wire = Rows[Channels[0]].Wire;
		let Findings = Validate::Rows(&Rows);
		assert!(Findings.iter().any(|Each| Each.contains("duplicate Channel wire")), "{Findings:?}");
		let mut Rows = Base_Rows();
		let Events: Vec<usize> = Rows.iter().enumerate().filter(|(_, Each)| Each.Kind == Kind::Event).map(|(Index, _)| Index).collect();
		Rows[Events[1]].Variant = Rows[Events[0]].Variant;
		let Findings = Validate::Rows(&Rows);
		assert!(Findings.iter().any(|Each| Each.contains("duplicate Event variant")), "{Findings:?}");
	}

	#[test]
	fn Descriptor_Validate_Rejects_Missing_Wire_And_Unknown_Referents() {
		let mut Rows = Base_Rows();
		let Event = Rows.iter().position(|Each| Each.Kind == Kind::Event).expect("event row");
		Rows[Event].Wire = "";
		let Findings = Validate::Rows(&Rows);
		assert!(Findings.iter().any(|Each| Each.contains("needs a variant and a sky:// wire")), "{Findings:?}");
		let mut Rows = Base_Rows();
		let Route_Row = Rows.iter().position(|Each| matches!(Each.Route, Some(Route::DisabledWire { .. }))).expect("disabled route");
		Rows[Route_Row].Route = Some(Route::DisabledWire { Wire: "missing:wire", Reason: "test" });
		let Findings = Validate::Rows(&Rows);
		assert!(Findings.iter().any(|Each| Each.contains("is not a Channel wire")), "{Findings:?}");
		let mut Rows = Base_Rows();
		let Binding_Row = Rows.iter().position(|Each| Each.Binding.is_some()).expect("binding row");
		Rows[Binding_Row].Binding = Some(Binding::ChannelEvent { Channel: "TestChannel", Event: "TestEvent", Wire: "sky://missing" });
		let Findings = Validate::Rows(&Rows);
		assert!(Findings.iter().any(|Each| Each.contains("is not a SkyEvent wire")), "{Findings:?}");
	}

	#[test]
	fn Descriptor_Validate_Rejects_Bad_Command_Spec() {
		let mut Rows = Base_Rows();
		let Command = Rows.iter().position(|Each| Each.Command.is_some()).expect("command row");
		let mut Spec = Rows[Command].Command.expect("command spec");
		Spec.Channel = "WrongChannel";
		Spec.Capability = "";
		Spec.Args = Bad_Args;
		Rows[Command].Command = Some(Spec);
		let Findings = Validate::Rows(&Rows);
		assert!(Findings.iter().any(|Each| Each.contains("channel field disagrees")), "{Findings:?}");
		assert!(Findings.iter().any(|Each| Each.contains("is missing result/target/capability/context/contract")), "{Findings:?}");
		assert!(Findings.iter().any(|Each| Each.contains("incomplete argument")), "{Findings:?}");
	}
}
