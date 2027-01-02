//! # CommandWire::Render: deterministic typed Rust projection and certificate
//!
//! ## Contract
//!
//! - `Rust(&Output)`: renders the typed command-wire module
//!   `Element/Mountain/Configuration/Generated/IPC/CommandWire.rs`: the serde
//!   wire enums `FileCommand`/`DomainCommand`, their `ALL`/`COUNT`/`As_Str`/
//!   `From_Str` accessors, the `(variant, channel, wire)` row tables
//!   `FILE_ROWS`/`DOMAIN_ROWS`, the compile-time `Valid` assertions, and the
//!   `wire()` inherent impls for both decoded `CommandRuntime` command enums
//!   (`Command::File::Enum` and `Command::Domain::Enum`). Output is
//!   deterministic: stable row order, no timestamps, trailing newline.
//! - `Certificate_Text` / `Stamp` / `Stamp_Provenance`: build the canonical
//!   `Land.Certificate/1` document (`CheckedIn`) with the engine base key,
//!   seven input digest rows, the generated Rust output digest row and computed
//!   invariants; `Provenance` fills the engine certificate with the same fields
//!   so `Outcome.Certificate` equals the committed certificate.
//! - `Artifacts`: the generated Rust module and its `.certificate.json`.
//!
//! ## Limits
//!
//! - Rendering only; writes happen through `Hosted::Derivation::Machine::Emit`.
//! - The generated module is data plus the wire dispatch; it owns no decoding
//!   or handler behaviour.

use super::{
	Derive::Domain,
	Facts,
	Model::{Output, Output_Schema, Table},
};

/// Stable domain id, also the generation-ledger generator id.
pub const Domain_ID: &str = "Maintain.CommandWire";

/// Semantic version of the command-wire derivation.
pub const Domain_Version: &str = "command-wire/1";

/// Producer stamped into the generated banner and the certificate.
pub const Generator: &str = "Maintain CommandWire";

/// Exact regeneration command recorded in the certificate and ledger.
pub const Regen: &str = "cargo run -q -p Maintain -- CommandWire";

/// Repository-relative path of the generated Rust module.
pub const Rust_Path: &str =
	"Element/Mountain/Configuration/Generated/IPC/CommandWire.rs";

/// Repository-relative path of the generated certificate.
pub const Certificate_Path: &str =
	"Element/Mountain/Configuration/Generated/IPC/CommandWire.certificate.json";

/// The shared provenance identity of this generator.
pub fn Provenance_Generator() -> Hosted::Provenance::Emit::Generator {
	Hosted::Provenance::Emit::Generator::New(
		Generator,
		Domain_Version,
		Domain_ID,
		Regen,
	)
}

/// Static description of one rendered command table.
struct Table_Spec {
	Name: &'static str,

	Enum_Name: &'static str,

	Rows_Name: &'static str,

	Wires_Name: &'static str,

	Build_Name: &'static str,

	Impl_Path: &'static str,

	Feature: &'static str,

	Label: &'static str,
}

/// The two command tables in canonical order (file first, then non-file).
const Specs: [Table_Spec; 2] = [
	Table_Spec {
		Name: "ReactorCommands",

		Enum_Name: "FileCommand",

		Rows_Name: "FILE_ROWS",

		Wires_Name: "FILE_WIRES",

		Build_Name: "Build_File_Rows",

		Impl_Path: "crate::IPC::CommandRuntime::Command::File::Enum",

		Feature: "ReactorCommands",

		Label: "file",
	},
	Table_Spec {
		Name: "ReactorDomainCommands",

		Enum_Name: "DomainCommand",

		Rows_Name: "DOMAIN_ROWS",

		Wires_Name: "DOMAIN_WIRES",

		Build_Name: "Build_Domain_Rows",

		Impl_Path: "crate::IPC::CommandRuntime::Command::Domain::Enum",

		Feature: "ReactorDomainCommands",

		Label: "non-file domain",
	},
];

/// Module header of the generated Rust file.
const Header: &str = include_str!("Render/Header.template");

/// Rust string literal for one wire or variant name.
fn Rust_Str(Text: &str) -> String { format!("{:?}", Text) }

/// Render one table's wire enum, accessors, row table, const assertions and
/// `wire()` dispatch into `Out`.
fn Render_Table(Out: &mut String, Spec: &Table_Spec, Table: &Table) {
	let Enum_Name = Spec.Enum_Name;

	let Rows_Name = Spec.Rows_Name;

	let Label = Spec.Label;

	let mut Variants = String::new();

	for Row in &Table.Rows {
		let _ = write!(
			Variants,
			"\n\t/// `{}`\n\t#[serde(rename = {})]\n\t{},\n",
			Row.Wire,
			Rust_Str(&Row.Wire),
			Row.Variant
		);
	}

	let mut All = String::new();

	for Row in &Table.Rows {
		let _ = write!(All, "\t\tSelf::{},\n", Row.Variant);
	}

	let Count = Table.Rows.len().to_string();

	let mut Wires = String::new();

	for Row in &Table.Rows {
		let _ = write!(Wires, "\t{},\n", Rust_Str(&Row.Wire));
	}

	let mut Pool: Vec<&str> = Vec::new();

	let mut Variant_Column: Vec<u16> = Vec::new();

	let mut Channel_Column: Vec<u16> = Vec::new();

	for Row in &Table.Rows {
		Variant_Column.push(Intern(&mut Pool, &Row.Variant));

		Channel_Column.push(Intern(&mut Pool, &Row.Channel));
	}

	let mut Row_Strings = String::new();

	for Value in &Pool {
		let _ = write!(Row_Strings, "\t{},\n", Rust_Str(Value));
	}

	let Row_Count = Table.Rows.len().to_string();

	let mut Wire_Arms = String::new();

	for Row in &Table.Rows {
		let Pattern = if Row.Has_Fields {
			format!("Self::{} {{ .. }}", Row.Variant)
		} else {
			format!("Self::{}", Row.Variant)
		};

		Wire_Arms.push_str(&::Generator::Render::Template::Fill(
			include_str!("Render/Wire_Arm.template"),
			&[
				("PATTERN", Pattern.as_str()),
				("ENUM_NAME", Enum_Name),
				("VARIANT", Row.Variant.as_str()),
			],
		));
	}

	Out.push_str(&::Generator::Render::Template::Fill(
		include_str!("Render/Table.template"),
		&[
			("LABEL", Label),
			("TABLE_NAME", Spec.Name),
			("FEATURE", Spec.Feature),
			("IMPL_PATH", Spec.Impl_Path),
			("ENUM_NAME", Enum_Name),
			("ROWS_NAME", Rows_Name),
			("WIRES_CONST", Spec.Wires_Name),
			("WIRES", Wires.as_str()),
			("BUILD_NAME", Spec.Build_Name),
			("ROW_COUNT", Row_Count.as_str()),
			("ROW_POOL_NAME", format!("{Rows_Name}_STRINGS").as_str()),
			("ROW_VARIANT_NAME", format!("{Rows_Name}_VARIANT").as_str()),
			("ROW_CHANNEL_NAME", format!("{Rows_Name}_CHANNEL").as_str()),
			("ROW_STRINGS", Row_Strings.as_str()),
			("ROW_VARIANT", &Column_Text(&Variant_Column)),
			("ROW_CHANNEL", &Column_Text(&Channel_Column)),
			("VARIANTS", Variants.as_str()),
			("ALL", All.as_str()),
			("COUNT", Count.as_str()),
			("WIRE_ARMS", Wire_Arms.as_str()),
		],
	));
}

/// Intern one string into the table pool and return its `u16` index.
fn Intern<'a>(Pool: &mut Vec<&'a str>, Value: &'a str) -> u16 {
	if let Some(Index) = Pool.iter().position(|Each| *Each == Value) {
		return Index as u16;
	}

	Pool.push(Value);

	(Pool.len() - 1) as u16
}

/// Format one `u16` column, sixteen values per line.
fn Column_Text(Values: &[u16]) -> String {
	let mut Out = String::new();

	for Chunk in Values.chunks(16) {
		let _ = write!(Out, "\t");

		for (Index, Each) in Chunk.iter().enumerate() {
			if Index > 0 {
				let _ = write!(Out, ", ");
			}

			let _ = write!(Out, "{Each}");
		}

		Out.push_str(",\n");
	}

	Out
}

/// Render the generated Rust command-wire module.
pub fn Rust(Output: &Output) -> String {
	let mut Out = String::new();

	Out.push_str(Header);

	for Spec in &Specs {
		let Some(Table) =
			Output.Tables.iter().find(|Each| Each.Name == Spec.Name)
		else {
			continue;
		};

		Render_Table(&mut Out, Spec, Table);
	}

	Out.push_str(&Render_Containers());

	// One trailing newline; no trailing blank line (mirrors `Artifacts` bytes).
	while Out.ends_with("\n\n") {
		Out.pop();
	}

	Out
}

/// Render the canonical Container projection of both command-wire tables.
fn Render_Containers() -> String {
	r##"
/// Canonical Container projection of the generated command-wire rows.
pub mod Containers {
	use Common::Notice::{
		AbilityFields, Channel, ContainerMeasure, ContextFields, FacetRow, LayoutFields, Link,
		LinkFields, Notice, NoticeFacet, NoticeStatus, OriginFields, Provides, Routes, RuleFields,
		ShapeFields, StoreFields, ViewFields, WireFields,
	};

	/// Typed Body of one command-wire Container row.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct Body {
		pub Variant:String,
		pub Channel:String,
		pub Wire:String,
		pub Table:String,
	}

	/// Container subject Kind of one command-wire row.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
	pub struct CommandWireSubject;

	impl Common::Notice::Kind for CommandWireSubject {
		type Body = Body;
		type Status = NoticeStatus::Enum;
		type Authority = String;
		type Rule = RuleFields;
		type Origin = OriginFields;
		type Measure = ContainerMeasure;
		type Context = ContextFields;
		type Link = LinkFields;
		type Ability = AbilityFields;
		type View = ViewFields;
		type Store = StoreFields;
		type Layout = LayoutFields;
		type Wire = WireFields;
		type Shape = ShapeFields;
		type Channel = Channel;
		type Facets = Vec<FacetRow::Struct>;
		const Name:&'static str = "CommandWire";
	}

	/// One command-wire Container row: `Notice<CommandWireSubject>`.
	pub type CommandWireNotice = Notice<CommandWireSubject>;

	fn Rows_Of(Table:&str, Rows:&[(&'static str, &'static str, &'static str)]) -> Vec<CommandWireNotice> {
		Rows
			.iter()
			.map(|(Variant, Channel, Wire)| {
				let NoticeID = format!("CommandWire:{Wire}");
				let Facets = vec![
					FacetRow::Struct {
						ID:format!("{NoticeID}/Metadata"),
						Facet:NoticeFacet::Enum::Metadata,
						Subject:NoticeID.clone(),
						Name:String::from("Wire"),
						Value:Wire.to_string(),
						Source:String::from("CommandWire"),
						Provenance:String::from("Maintain.CommandWire"),
						Weight:1,
					},
					FacetRow::Struct {
						ID:format!("{NoticeID}/Session"),
						Facet:NoticeFacet::Enum::Session,
						Subject:NoticeID.clone(),
						Name:String::from("Table"),
						Value:Table.to_string(),
						Source:String::from("CommandWire"),
						Provenance:String::from("Maintain.CommandWire"),
						Weight:1,
					},
				];
				CommandWireNotice::From_Parts(
					NoticeID,
					Body { Variant:Variant.to_string(), Channel:Channel.to_string(), Wire:Wire.to_string(), Table:Table.to_string() },
					NoticeStatus::Enum::Declared,
					String::from("CommandWire"),
					RuleFields::default(),
					OriginFields {
						Generator:String::from("Maintain.CommandWire"),
						Upstream_Version:String::from("command-wire/1"),
						Upstream_Digest:String::new(),
						Certificate:String::new(),
						Source:String::from("Element/Mountain/Configuration/Generated/IPC/CommandWire.rs"),
					},
					ContainerMeasure::default(),
					ContextFields::default(),
					LinkFields::default(),
					AbilityFields::default(),
					ViewFields::default(),
					StoreFields::default(),
					LayoutFields::default(),
					WireFields::default(),
					ShapeFields::default(),
					Channel::default(),
					Facets,
				)
			})
			.collect()
	}

	/// Every file and domain command-wire row as a canonical Container row.
	pub fn Rows() -> Vec<CommandWireNotice> {
		let mut Out = Rows_Of("ReactorCommands", super::FILE_ROWS);
		Out.extend(Rows_Of("ReactorDomainCommands", super::DOMAIN_ROWS));
		Out
	}

	/// Every `Routes` Link from a command-wire row to its channel wire identity.
	pub fn Routes_Links() -> Vec<Link<Routes>> {
		Rows().iter().map(|Row| Link::<Routes>::New(Row.NoticeID.clone(), format!("Channel:{}", Row.Body.Wire), String::from("wire"))).collect()
	}

	/// Every `Provides` Link from a command-wire row to its variant identity.
	pub fn Provides_Links() -> Vec<Link<Provides>> {
		Rows().iter().map(|Row| Link::<Provides>::New(Row.NoticeID.clone(), format!("Variant:{}", Row.Body.Variant), String::from("variant"))).collect()
	}

	/// Every `Implements` Link from a command-wire row to the CommandDescriptor notice carrying Context/Contract facets.
	pub fn Implements_Links() -> Vec<Link<Common::Notice::Implements>> {
		Rows().iter().map(|Row| Link::<Common::Notice::Implements>::New(Row.NoticeID.clone(), format!("CommandDescriptor:{}", Row.Body.Wire), String::from("descriptor"))).collect()
	}
}
"##.to_string()
}

/// Number of check rows at one level.
fn Count(Output: &Output, Level: &str) -> usize {
	Output.Checks.iter().filter(|Each| Each.Level == Level).count()
}

/// Computed structural invariants of the typed tables.
pub fn Invariants(Output: &Output) -> Vec<Hosted::Certificate::Invariant> {
	use Hosted::Certificate::Invariant;

	let Errors = Count(Output, "error");

	let Pass = Count(Output, "pass");

	let Rows: usize = Output.Tables.iter().map(|Each| Each.Row_Count).sum();

	let Shapes_Ok = Output.Schema == Output_Schema
		&& Output.Tables.len() == 2
		&& Output.Tables.iter().all(|Each| {
			Each.Row_Count == Each.Rows.len() && !Each.Rows.is_empty()
		})
		&& Output.Tables.iter().flat_map(|Each| Each.Rows.iter()).all(|Row| {
			!Row.Variant.is_empty()
				&& !Row.Channel.is_empty()
				&& !Row.Wire.is_empty()
		});

	vec![
		Invariant {
			ID: String::from("Schema"),

			Ok: Output.Schema == Output_Schema,

			Detail: Output.Schema.clone(),
		},
		Invariant {
			ID: String::from("Tables"),

			Ok: Shapes_Ok,

			Detail: format!("tables={} rows={Rows}", Output.Tables.len()),
		},
		Invariant {
			ID: String::from("Checks"),

			Ok: Errors == 0,

			Detail: format!(
				"pass={Pass} errors={Errors} warnings={}",
				Count(Output, "warning")
			),
		},
	]
}

/// Fill the canonical provenance fields from the typed output.
pub fn Stamp(
	Input: &super::Derive::Input,

	Output: &Output,

	Rust_Text: &str,

	Certificate: &mut Hosted::Derivation::Certificate,
) {
	Hosted::Provenance::Emit::Attach(&Provenance_Generator(), Certificate);

	Certificate.Inputs = Facts::Inputs
		.iter()
		.map(|&Relative| {
			if Input.Root.join(Relative).is_dir() {
				Hosted::Certificate::DigestRow::From_Directory(
					&Input.Root,
					Relative,
				)
			} else {
				Hosted::Certificate::DigestRow::From_File(&Input.Root, Relative)
			}
		})
		.collect::<Result<Vec<_>, String>>()
		.unwrap_or_default();

	Certificate.Outputs = vec![
		Hosted::Certificate::DigestRow::From_Text(Rust_Path, Rust_Text)
			.With_Policy("CheckedIn"),
	];

	Certificate.Invariants = Invariants(Output);

	let mut Metadata: BBTreeMap<String, serde_json::Value> = BBTreeMap::new();

	Metadata.insert(
		String::from("Checks"),
		serde_json::json!(Count(Output, "pass")),
	);

	Metadata.insert(
		String::from("Errors"),
		serde_json::json!(Count(Output, "error")),
	);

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

	Metadata.insert(
		String::from("Schema"),
		serde_json::Value::String(Output.Schema.clone()),
	);

	Metadata.insert(
		String::from("Warnings"),
		serde_json::json!(Count(Output, "warning")),
	);

	Certificate.Metadata = Metadata;
}

/// Render the canonical `Land.Certificate/1` provenance document.
pub fn Certificate_Text(
	Input: &super::Derive::Input,

	Output: &Output,

	Rust_Text: &str,
) -> String {
	let Key = Hosted::Derivation::Machine::New()
		.Key_Of::<Domain>(Input)
		.unwrap_or_else(|_| Hosted::Derivation::Key(String::new()));

	let mut Certificate =
		Hosted::Provenance::Emit::Draft(&Provenance_Generator(), &Key, &[]);

	Stamp(Input, Output, Rust_Text, &mut Certificate);

	Hosted::Provenance::Emit::JSON(&Certificate)
		.unwrap_or_else(|_| String::from("{}\n"))
}

/// Fill the engine certificate with the same fields as the committed one.
pub fn Stamp_Provenance(
	Input: &super::Derive::Input,

	Output: &Output,

	Certificate: &mut Hosted::Derivation::Certificate,
) {
	let Rust_Text = Rust(Output);

	Stamp(Input, Output, &Rust_Text, Certificate);
}

/// Declared `COUNT` values of the generated wire enums, in table order.
pub fn Declared_Counts(Text: &str) -> Vec<usize> {
	let mut Out: Vec<usize> = Vec::new();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		let Some(Rest) = Trimmed.strip_prefix("pub const COUNT:usize = ")
		else {
			continue;
		};

		let Some(Value) = Rest.strip_suffix("usize;") else {
			continue;
		};

		if let Ok(Count) = Value.parse::<usize>() {
			Out.push(Count);
		}
	}

	Out
}

/// Refuse a committed generated module whose declared enum counts drift from
/// the derived tables.
pub fn Drift(Output: &Output, Committed: &str) -> Result<(), String> {
	let Declared = Declared_Counts(Committed);

	let Derived: Vec<usize> =
		Output.Tables.iter().map(|Each| Each.Row_Count).collect();

	if Declared != Derived {
		return Err(format!(
			"command-wire generated row-count drift: committed COUNT {Declared:?} != derived row counts {Derived:?}"
		));
	}

	Ok(())
}

/// Build the generated Rust module and certificate under `Input.Root`.
pub fn Artifacts(
	Input: &super::Derive::Input,

	Output: &Output,
) -> Vec<Hosted::Derivation::Artifact> {
	let Rust_Text = Rust(Output);

	let Certificate_Text = Certificate_Text(Input, Output, &Rust_Text);

	vec![
		Hosted::Derivation::Artifact::New(
			Input.Root.join(Rust_Path),
			Rust_Text,
		),
		Hosted::Derivation::Artifact::New(
			Input.Root.join(Certificate_Path),
			Certificate_Text,
		),
	]
}

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
