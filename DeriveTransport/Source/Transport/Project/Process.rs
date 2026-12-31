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

	let Upstream_Rows = Store::Upstream::VSCodeProcessModel::Read(&Store_Path)
		.map_err(|Why| format!("process: VSCodeProcessModel rows: {Why}"))?;

	let mut Upstream_Groups:BTreeMap<String, ProcessRow::Struct> = BTreeMap::new();

	for Row in &Upstream_Rows {
		let Name = match Row.Process.trim().is_empty() { true => Row.Role.clone(), false => Row.Process.clone() };
		let Schema = match Row.Role.to_lowercase().as_str() {
			Role if Role.contains("protocol") || Role.contains("rpc") || Role.contains("extension") => "MainThreadProtocol",
			Role if Role.contains("api") || Role.contains("dts") => "ExtensionAPI",
			_ => "SurfaceDescriptor",
		};
		let Entry = Upstream_Groups.entry(Name.clone()).or_insert_with(|| ProcessRow::Struct {
			ID:format!("process/{}", Name.to_lowercase()), Name:Name.clone(), Kind:match Row.Kind.is_empty() { true => Row.Role.clone(), false => Row.Kind.clone() }, Platform:String::new(), Profile:String::new(), Owner:match Row.Owner.is_empty() { true => String::from("External"), false => Row.Owner.clone() }, Lifecycle:String::from("Declared"), Supported_Schemas:Vec::new(), Instances:Vec::new(), Capabilities:vec![String::from("Surface")], Coverage:String::from("Supported"), Support_Score:100, Status:String::from("Declared"), Verification:String::from("Static"), Provenance:match Row.Source.is_empty() { true => String::from("Store::Upstream::VSCodeProcessModel"), false => Row.Source.clone() }, Weight:1,
		});
		if !Entry.Supported_Schemas.iter().any(|Each| Each == Schema) { Entry.Supported_Schemas.push(Schema.to_string()); }
		if !Row.Entry.is_empty() && !Entry.Instances.contains(&Row.Entry) && Entry.Instances.len() < 32 { Entry.Instances.push(Row.Entry.clone()); }
		if !Row.Host.is_empty() && !Entry.Capabilities.contains(&Row.Host) { Entry.Capabilities.push(Row.Host.clone()); }
	}

	Rows.extend(Upstream_Groups.into_values());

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
/// Render the typed Rust Process projection (ProcessSchema marker + typed rows).
pub fn RenderRust(Rows:&[ProcessRow::Struct]) -> String {
	let mut Out = String::from("// Generated by Maintain Codegen Transport; do not edit.\n// Canonical Process projection (Common::Surface::Schema::ProcessSchema).\n\n");
	Out.push_str(&format!("/// Number of generated Process rows.\npub const PROCESS_COUNT:usize = {}usize;\n\n", Rows.len()));
	Out.push_str("/// Every generated Process row.\npub fn Process_Rows() -> Vec<Common::Surface::Schema::ProcessRow::Struct> {\n\tvec![\n");
	for Row in Rows {
		Out.push_str(&format!("\t\tCommon::Surface::Schema::ProcessRow::Struct {{ ID:{:?}.to_string(), Name:{:?}.to_string(), Kind:{:?}.to_string(), Platform:{:?}.to_string(), Profile:{:?}.to_string(), Owner:{:?}.to_string(), Lifecycle:{:?}.to_string(), Supported_Schemas:vec![{}], Instances:vec![{}], Capabilities:vec![{}], Coverage:{:?}.to_string(), Support_Score:{}, Status:{:?}.to_string(), Verification:{:?}.to_string(), Provenance:{:?}.to_string(), Weight:{} }},\n",
			Row.ID, Row.Name, Row.Kind, Row.Platform, Row.Profile, Row.Owner, Row.Lifecycle,
			Row.Supported_Schemas.iter().map(|Each| format!("{:?}.to_string()", Each)).collect::<Vec<_>>().join(", "),
			Row.Instances.iter().map(|Each| format!("{:?}.to_string()", Each)).collect::<Vec<_>>().join(", "),
			Row.Capabilities.iter().map(|Each| format!("{:?}.to_string()", Each)).collect::<Vec<_>>().join(", "),
			Row.Coverage, Row.Support_Score, Row.Status, Row.Verification, Row.Provenance, Row.Weight));
	}
	Out.push_str("\t]\n}\n\n");
	Out.push_str("Common::Schema_Instance_Generated!(GeneratedProcessSchema, Common::Surface::Schema::ProcessRow::Struct, Common::Surface::Graph::NodeKind::Enum::Process, \"Process\", &[\"ID\", \"Name\", \"Kind\", \"Platform\", \"Profile\", \"Owner\", \"Lifecycle\", \"Supported_Schemas\", \"Instances\", \"Capabilities\", \"Coverage\", \"Support_Score\", \"Status\", \"Verification\", \"Provenance\", \"Weight\"], Process_Rows, Process_Count);\n");
	Out.push_str("/// Generated process row count accessor.\npub fn Process_Count() -> usize { PROCESS_COUNT }\n");
	Out
}

/// Render the typed TypeScript Process projection.
pub fn RenderTs(Rows:&[ProcessRow::Struct]) -> String {
	let mut Out = String::from("// Generated by Maintain Codegen Transport; do not edit.\n// Canonical Process projection (one row per derived process).\n\nexport interface ProcessRow {\n\treadonly ID: string;\n\treadonly Name: string;\n\treadonly Kind: string;\n\treadonly Platform: string;\n\treadonly Profile: string;\n\treadonly Owner: string;\n\treadonly Lifecycle: string;\n\treadonly Supported_Schemas: readonly string[];\n\treadonly Instances: readonly string[];\n\treadonly Capabilities: readonly string[];\n\treadonly Coverage: string;\n\treadonly Support_Score: number;\n\treadonly Status: string;\n\treadonly Verification: string;\n\treadonly Provenance: string;\n\treadonly Weight: number;\n}\n\n");
	Out.push_str("export const ProcessRows: readonly ProcessRow[] = [\n");
	for Row in Rows {
		Out.push_str(&format!("\t{{ ID:{:?}, Name:{:?}, Kind:{:?}, Platform:{:?}, Profile:{:?}, Owner:{:?}, Lifecycle:{:?}, Supported_Schemas:[{}], Instances:[{}], Capabilities:[{}], Coverage:{:?}, Support_Score:{}, Status:{:?}, Verification:{:?}, Provenance:{:?}, Weight:{} }},\n",
			Row.ID, Row.Name, Row.Kind, Row.Platform, Row.Profile, Row.Owner, Row.Lifecycle,
			Row.Supported_Schemas.iter().map(|Each| format!("{:?}", Each)).collect::<Vec<_>>().join(", "),
			Row.Instances.iter().map(|Each| format!("{:?}", Each)).collect::<Vec<_>>().join(", "),
			Row.Capabilities.iter().map(|Each| format!("{:?}", Each)).collect::<Vec<_>>().join(", "),
			Row.Coverage, Row.Support_Score, Row.Status, Row.Verification, Row.Provenance, Row.Weight));
	}
	Out.push_str("];\n\n");
	Out.push_str(&format!("export const ProcessCount = {};\n", Rows.len()));
	Out
}
/// Project Process rows to `Store::Derived::Kind::Process` rows.
pub fn Derived_Rows(Rows:&[ProcessRow::Struct], Source_Digest:&str) -> Vec<Store::Derived::Row::Type> {
	let Provenance = "Maintain.Codegen.Transport@Process/1";
	Rows.iter().map(|Row| Store::Derived::Row::Type {
		Kind:Store::Derived::Kind::Enum::Process,
		Key:Row.ID.clone(),
		Values:vec![
			Text_Column("Capabilities", &Row.Capabilities.join(",")),
			Text_Column("Coverage", &Row.Coverage),
			Text_Column("ID", &Row.ID),
			Text_Column("Instances", &Row.Instances.join(",")),
			Text_Column("Kind", &Row.Kind),
			Text_Column("Lifecycle", &Row.Lifecycle),
			Text_Column("Name", &Row.Name),
			Text_Column("Owner", &Row.Owner),
			Text_Column("Platform", &Row.Platform),
			Text_Column("Profile", &Row.Profile),
			Text_Column("Provenance", &Row.Provenance),
			Text_Column("Status", &Row.Status),
			Text_Column("SupportedSchemas", &Row.Supported_Schemas.join(",")),
			Unsigned_Column("SupportScore", u64::from(Row.Support_Score)),
			Text_Column("Verification", &Row.Verification),
			Unsigned_Column("Weight", u64::from(Row.Weight)),
		],
		Provenance:Provenance.to_string(),
		Source_Digest:Source_Digest.to_string(),
	}).collect()
}

fn Text_Column(Name:&str, Value:&str) -> Store::Derived::Column::Type { Store::Derived::Column::Type { Name:Name.to_string(), Value:Store::Derived::Value::Enum::Text(Value.to_string()) } }
fn Unsigned_Column(Name:&str, Value:u64) -> Store::Derived::Column::Type { Store::Derived::Column::Type { Name:Name.to_string(), Value:Store::Derived::Value::Enum::Unsigned(Value) } }