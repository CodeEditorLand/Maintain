//! # CommandWire::Render: deterministic typed Rust projection and certificate
//!
//! ## Contract
//!
//! - `Rust(&Output)`: renders the typed command-wire module
//!   `Element/Mountain/Configuration/Generated/IPC/CommandWire.rs`: the serde
//!   wire enums `FileCommand`/`DomainCommand`, their `ALL`/`COUNT`/`As_Str`/
//!   `From_Str` accessors, the `(variant, channel, wire)` row tables
//!   `FILE_ROWS`/`DOMAIN_ROWS`, the compile-time `Valid` assertions, and the
//!   `wire()` inherent impls for both decoded `Command::Enum` types. Output is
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

use std::collections::BTreeMap;

use super::{
	Derive::Domain,
	Facts,
	Model::{Output, Output_Schema, Table},
};

/// Stable domain id, also the generation-ledger generator id.
pub const Domain_ID:&str = "Maintain.CommandWire";

/// Semantic version of the command-wire derivation.
pub const Domain_Version:&str = "command-wire/1";

/// Producer stamped into the generated banner and the certificate.
pub const Generator:&str = "Maintain CommandWire";

/// Exact regeneration command recorded in the certificate and ledger.
pub const Regen:&str = "cargo run -q -p Maintain -- CommandWire";

/// Repository-relative path of the generated Rust module.
pub const Rust_Path:&str =
	"Element/Mountain/Configuration/Generated/IPC/CommandWire.rs";

/// Repository-relative path of the generated certificate.
pub const Certificate_Path:&str =
	"Element/Mountain/Configuration/Generated/IPC/CommandWire.certificate.json";

/// Static description of one rendered command table.
struct Table_Spec {
	Name:&'static str,

	Enum_Name:&'static str,

	Rows_Name:&'static str,

	Impl_Path:&'static str,

	Feature:&'static str,

	Label:&'static str,
}

/// The two command tables in canonical order (file first, then non-file).
const Specs:[Table_Spec; 2] = [
	Table_Spec {
		Name:"ReactorCommands",

		Enum_Name:"FileCommand",

		Rows_Name:"FILE_ROWS",

		Impl_Path:"crate::IPC::ReactorCommands::Command::Enum",

		Feature:"ReactorCommands",

		Label:"file",
	},
	Table_Spec {
		Name:"ReactorDomainCommands",

		Enum_Name:"DomainCommand",

		Rows_Name:"DOMAIN_ROWS",

		Impl_Path:"crate::IPC::ReactorDomainCommands::Command::Enum",

		Feature:"ReactorDomainCommands",

		Label:"non-file domain",
	},
];

/// Module header of the generated Rust file.
const Header:&str = include_str!("Render/Header.template");

/// Rust string literal for one wire or variant name.
fn Rust_Str(Text:&str) -> String { format!("{:?}", Text) }

/// Render one table's wire enum, accessors, row table, const assertions and
/// `wire()` dispatch into `Out`.
fn Render_Table(Out:&mut String, Spec:&Table_Spec, Table:&Table) {
	let Enum_Name = Spec.Enum_Name;

	let Rows_Name = Spec.Rows_Name;

	let Label = Spec.Label;

	let mut Variants = String::new();

	for Row in &Table.Rows {
		Variants.push_str(&format!(
			"\n\t/// `{}`\n\t#[serde(rename = {})]\n\t{},\n",
			Row.Wire,
			Rust_Str(&Row.Wire),
			Row.Variant
		));
	}

	let mut All = String::new();

	for Row in &Table.Rows {
		All.push_str(&format!("\t\tSelf::{},\n", Row.Variant));
	}

	let Count = Table.Rows.len().to_string();

	let mut As_Str_Arms = String::new();

	for Row in &Table.Rows {
		let Wire = Rust_Str(&Row.Wire);

		As_Str_Arms.push_str(&crate::Render::Template::Fill(
			include_str!("Render/As_Str_Arm.template"),
			&[("VARIANT", Row.Variant.as_str()), ("WIRE", Wire.as_str())],
		));
	}

	let mut Rows = String::new();

	for Row in &Table.Rows {
		Rows.push_str(&format!(
			"\t({}, {}, {}),\n",
			Rust_Str(&Row.Variant),
			Rust_Str(&Row.Channel),
			Rust_Str(&Row.Wire)
		));
	}

	let mut Wire_Arms = String::new();

	for Row in &Table.Rows {
		let Pattern = if Row.Has_Fields {
			format!("Self::{} {{ .. }}", Row.Variant)
		} else {
			format!("Self::{}", Row.Variant)
		};

		Wire_Arms.push_str(&crate::Render::Template::Fill(
			include_str!("Render/Wire_Arm.template"),
			&[
				("PATTERN", Pattern.as_str()),
				("ENUM_NAME", Enum_Name),
				("VARIANT", Row.Variant.as_str()),
			],
		));
	}

	Out.push_str(&crate::Render::Template::Fill(
		include_str!("Render/Table.template"),
		&[
			("LABEL", Label),
			("TABLE_NAME", Spec.Name),
			("FEATURE", Spec.Feature),
			("IMPL_PATH", Spec.Impl_Path),
			("ENUM_NAME", Enum_Name),
			("ROWS_NAME", Rows_Name),
			("VARIANTS", Variants.as_str()),
			("ALL", All.as_str()),
			("COUNT", Count.as_str()),
			("AS_STR_ARMS", As_Str_Arms.as_str()),
			("ROWS", Rows.as_str()),
			("WIRE_ARMS", Wire_Arms.as_str()),
		],
	));
}

/// Render the generated Rust command-wire module.
pub fn Rust(Output:&Output) -> String {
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

	// One trailing newline; no trailing blank line (mirrors `Artifacts` bytes).
	while Out.ends_with("\n\n") {
		Out.pop();
	}

	Out
}

/// Number of check rows at one level.
fn Count(Output:&Output, Level:&str) -> usize {
	Output.Checks.iter().filter(|Each| Each.Level == Level).count()
}

/// Computed structural invariants of the typed tables.
pub fn Invariants(Output:&Output) -> Vec<Hosted::Certificate::Invariant> {
	use Hosted::Certificate::Invariant;

	let Errors = Count(Output, "error");

	let Pass = Count(Output, "pass");

	let Rows:usize = Output.Tables.iter().map(|Each| Each.Row_Count).sum();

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
			ID:String::from("Schema"),

			Ok:Output.Schema == Output_Schema,

			Detail:Output.Schema.clone(),
		},
		Invariant {
			ID:String::from("Tables"),

			Ok:Shapes_Ok,

			Detail:format!("tables={} rows={Rows}", Output.Tables.len()),
		},
		Invariant {
			ID:String::from("Checks"),

			Ok:Errors == 0,

			Detail:format!(
				"pass={Pass} errors={Errors} warnings={}",
				Count(Output, "warning")
			),
		},
	]
}

/// Fill the canonical provenance fields from the typed output.
pub fn Stamp(
	Input:&super::Derive::Input,

	Output:&Output,

	Rust_Text:&str,

	Certificate:&mut Hosted::Derivation::Certificate,
) {
	Certificate.Generator = String::from(Generator);

	Certificate.Regen = String::from(Regen);

	Certificate.Policy = String::from("CheckedIn");

	Certificate.Inputs = Facts::Inputs
		.iter()
		.map(|&Relative| {
			Hosted::Certificate::DigestRow::From_File(&Input.Root, Relative)
		})
		.collect::<Result<Vec<_>, String>>()
		.unwrap_or_default();

	Certificate.Outputs = vec![
		Hosted::Certificate::DigestRow::From_Text(Rust_Path, Rust_Text)
			.With_Policy("CheckedIn"),
	];

	Certificate.Invariants = Invariants(Output);

	let mut Metadata:BTreeMap<String, serde_json::Value> = BTreeMap::new();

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
	Input:&super::Derive::Input,

	Output:&Output,

	Rust_Text:&str,
) -> String {
	let Key = Hosted::Derivation::Machine::New()
		.Key_Of::<Domain>(Input)
		.unwrap_or_else(|_| Hosted::Derivation::Key(String::new()));

	let mut Certificate = Hosted::Derivation::Certificate {
		Schema:Hosted::Certificate::Schema.to_string(),

		Machine:Hosted::Derivation::MachineVersion.to_string(),

		Domain:Domain_ID.to_string(),

		Generator:String::new(),

		Version:Domain_Version.to_string(),

		Input:Key.clone(),

		Key,

		Dependencies:Vec::new(),

		Stages:Vec::new(),

		Inputs:Vec::new(),

		Outputs:Vec::new(),

		Findings:Vec::new(),

		Invariants:Vec::new(),

		Regen:String::new(),

		Policy:String::new(),

		Metadata:BTreeMap::new(),
	};

	Stamp(Input, Output, Rust_Text, &mut Certificate);

	Hosted::Certificate::JSON(&Certificate)
		.unwrap_or_else(|_| String::from("{}\n"))
}

/// Fill the engine certificate with the same fields as the committed one.
pub fn Stamp_Provenance(
	Input:&super::Derive::Input,

	Output:&Output,

	Certificate:&mut Hosted::Derivation::Certificate,
) {
	let Rust_Text = Rust(Output);

	Stamp(Input, Output, &Rust_Text, Certificate);
}

/// Build the generated Rust module and certificate under `Input.Root`.
pub fn Artifacts(
	Input:&super::Derive::Input,

	Output:&Output,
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
