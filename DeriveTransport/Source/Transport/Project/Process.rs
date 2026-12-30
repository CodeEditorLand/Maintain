//! # DeriveTransport::Transport::Project::Process: ProcessSchema rows derived from Store rows and Hosted::ProcessKind
//!
//! ## Contract
//! - `Fn(LandRoot)` derives one `Common::Surface::Schema::ProcessRow::Struct` per
//!   distinct `Hosted::ProcessKind::Fn` classification observed in the derived
//!   `MainThreadProtocol` and `Surface` rows: no hand process table exists.
//! - Each row maps the classifier label through
//!   `Common::Surface::Schema::ProcessGraph::From_Process_Kind`, records the
//!   supporting schema names and bounded instance keys, and is validated by
//!   `ProcessGraph::Coverage_Gate` before return.
//! - `Summary(Rows)` returns the Catalog coverage summary string.
//! ## Limits
//! - Derives only from existing Store rows; upstream process-model fact
//!   extraction and Codegen emission are the remaining follow-up.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use Common::Surface::Schema::{Process, ProcessGraph, ProcessRow};

/// Derives Process rows from the derived MainThreadProtocol and Surface rows.
pub fn Fn(LandRoot:&Path) -> Result<Vec<ProcessRow::Struct>, String> {
	let Store_Path = LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);
	let mut Groups:BTreeMap<String, (usize, BTreeSet<String>, Vec<String>)> = BTreeMap::new();

	let Protocol = Store::Derived::Read::Fn(&Store_Path, Store::Derived::Kind::Enum::MainThreadProtocol)
		.map_err(|Why| format!("process: MainThreadProtocol rows: {Why}"))?;

	for Row in &Protocol {
		let Shape = Cell(Row, "Shape");
		if Shape.is_empty() { continue; }
		let Label = Hosted::ProcessKind::Fn(&format!("ExtHostRPC/{Shape}"), "").to_string();
		let Entry = Groups.entry(Label).or_default();
		Entry.0 += 1;
		Entry.1.insert(String::from("MainThreadProtocol"));
		if Entry.2.len() < 32 { Entry.2.push(Row.Key.clone()); }
	}

	let Surface_Rows = Store::Derived::Read::Fn(&Store_Path, Store::Derived::Kind::Enum::Surface)
		.map_err(|Why| format!("process: Surface rows: {Why}"))?;

	for Row in &Surface_Rows {
		if Row.Key == "Summary" { continue; }
		let Member = Cell(Row, "Surface");
		if Member.is_empty() { continue; }
		let Label = Hosted::ProcessKind::Fn(&Member, "").to_string();
		let Schema = match Member.starts_with("ExtHostRPC/") { true => "MainThreadProtocol", false => match Member.starts_with("VSCodeAPI/") { true => "ExtensionAPI", false => "SurfaceDescriptor" } };
		let Entry = Groups.entry(Label).or_default();
		Entry.0 += 1;
		Entry.1.insert(Schema.to_string());
		if Entry.2.len() < 32 { Entry.2.push(Row.Key.clone()); }
	}

	let mut Rows:Vec<ProcessRow::Struct> = Vec::new();
	for (Label, (Count, Schemas, Instances)) in Groups {
		let Owner = match Label.as_str() { "RPC" => "Node", "Child" => "External", "Worker" => "Node", "MessagePort" => "Shared", "CDP" | "Renderer" => "StockTS", _ => "Rust" };
		let mut Row = ProcessGraph::From_Process_Kind(&Label, &Label, Owner);
		Row.Name = Row.Kind.clone();
		Row.ID = format!("process/{}", Row.Name.to_lowercase());
		Row.Supported_Schemas = Schemas.into_iter().collect();
		Row.Instances = Instances;
		Row.Capabilities = vec![String::from("Surface")];
		Row.Lifecycle = String::from("Derived");
		Row.Status = String::from("Derived");
		Row.Verification = String::from("Static");
		Row.Coverage = String::from("Supported");
		Row.Support_Score = if Count > 0 { 100 } else { 0 };
		Row.Provenance = String::from("Hosted::ProcessKind@Store::Derived");
		Row.Weight = 1;
		Rows.push(Row);
	}

	Rows.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));
	ProcessGraph::Coverage_Gate(&Rows, &["MainThreadProtocol", "SurfaceDescriptor", "ExtensionAPI"])?;
	Ok(Rows)
}

/// Catalog coverage summary over derived Process rows.
pub fn Summary(Rows:&[ProcessRow::Struct]) -> String {
	let Coverage = Process::Coverage_Of(Rows);
	format!("process rows={} supported={} unsupported={} disabled={} weighted={:.2}", Coverage.Total, Coverage.Supported, Coverage.Unsupported, Coverage.Disabled, Coverage.Weighted_Support)
}

fn Cell(Row:&Store::Derived::Row::Type, Name:&str) -> String {
	match Row.Values.iter().find(|Each| Each.Name == Name) {
		Some(Column) => match &Column.Value { Store::Derived::Value::Enum::Text(Text) => Text.clone(), _ => String::new() },
		None => String::new(),
	}
}
