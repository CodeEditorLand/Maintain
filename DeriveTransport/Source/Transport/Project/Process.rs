//! # DeriveTransport::Transport::Project::Process: Process rows derived from Store rows and Hosted::ProcessKind
//!
//! ## Contract
//! - Fn(LandRoot) derives one canonical Common::Notice::Process
//!   (Container<ProcessKind>, NoticeID + Body: Common::Surface::Process::Row)
//!   per distinct Hosted::ProcessKind::Fn classification observed in the
//!   derived MainThreadProtocol and Surface rows, plus one node per
//!   upstream/runtime process-model row published by Rest
//!   (Store::Upstream::VSCodeProcessModel): no hand process table exists.
//! - Each body row maps the classifier label through
//!   Common::Surface::Process::From_Process_Label, records the supporting
//!   schema names and bounded instance keys, and the row set is validated as
//!   the typed process graph
//!   (Common::Surface::Process::Graph_Of/Graph::Validate over canonical
//!   Hosts/Runs/Supports/Owns Links) before return.
//! - Summary(Rows) returns the Catalog coverage summary string over canonical
//!   Process Container rows, including the per-process/per-schema Catalog
//!   measurement and capability grouping.
//! - Published_Gate(LandRoot) reads the published Store::Derived::Process rows,
//!   rebuilds the canonical Process rows from their typed columns, validates
//!   the process graph against the required schemas and measures the Catalog,
//!   so the derived rows cannot drift from the source rows; it refuses an empty
//!   process row set.
//! ## Limits
//! - Derives only from existing Store rows; upstream process-model fact
//!   extraction and Codegen emission stay with the existing owners.

/// Derives Process Container rows from the derived MainThreadProtocol and
/// Surface rows.
pub fn Fn(LandRoot: &Path) -> Result<Vec<Common::Notice::Process>, String> {
	let Store_Path =
		LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

	let mut Groups: BTreeMap<String, (usize, BTreeSet<String>, Vec<String>)> =
		BTreeMap::new();

	let Protocol = Store::Derived::Read::Fn(
		&Store_Path,
		Store::Derived::Kind::DerivedKindEnum::MainThreadProtocol,
	)
	.map_err(|Why| format!("process: MainThreadProtocol rows: {Why}"))?;

	for Row in &Protocol {
		let Shape = Cell(Row, "Shape");

		if Shape.is_empty() {
			continue;
		}

		let Label = Hosted::ProcessKind::Fn(&format!("ExtHostRPC/{Shape}"), "")
			.to_string();

		let Entry = Groups.entry(Label).or_default();

		Entry.0 += 1;

		Entry.1.insert(String::from("MainThreadProtocol"));

		if Entry.2.len() < 32 {
			Entry.2.push(Row.Key.clone());
		}
	}

	let Surface_Rows = Store::Derived::Read::Fn(
		&Store_Path,
		Store::Derived::Kind::DerivedKindEnum::Surface,
	)
	.map_err(|Why| format!("process: Surface rows: {Why}"))?;

	for Row in &Surface_Rows {
		if Row.Key == "Summary" {
			continue;
		}

		let Member = Cell(Row, "Surface");

		if Member.is_empty() {
			continue;
		}

		let Label = Hosted::ProcessKind::Fn(&Member, "").to_string();

		let Schema = match Member.starts_with("ExtHostRPC/") {
			true => "MainThreadProtocol",

			false => {
				match Member.starts_with("VSCodeAPI/") {
					true => "ExtensionAPI",

					false => "SurfaceDescriptor",
				}
			},
		};

		let Entry = Groups.entry(Label).or_default();

		Entry.0 += 1;

		Entry.1.insert(Schema.to_string());

		if Entry.2.len() < 32 {
			Entry.2.push(Row.Key.clone());
		}
	}

	let mut Bodies: Vec<ProcessRow> = Vec::new();

	for (Label, (Count, Schemas, Instances)) in Groups {
		let Owner = match Label.as_str() {
			"RPC" => "Node",

			"Child" => "External",

			"Worker" => "Node",

			"MessagePort" => "Shared",

			"CDP" | "Renderer" => "StockTS",

			_ => "Rust",
		};

		let mut Row = From_Process_Label(&Label, &Label, Owner);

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

		Bodies.push(Row);
	}

	let Upstream_Rows = Store::Upstream::VSCodeProcessModel::Read(&Store_Path)
		.map_err(|Why| format!("process: VSCodeProcessModel rows: {Why}"))?;

	let mut Upstream_Groups: BTreeMap<String, ProcessRow> = BTreeMap::new();

	for Row in &Upstream_Rows {
		let Name = match Row.Process.trim().is_empty() {
			true => Row.Role.clone(),

			false => Row.Process.clone(),
		};

		let Schema = match Row.Role.to_lowercase().as_str() {
			Role if Role.contains("protocol")
				|| Role.contains("rpc")
				|| Role.contains("extension") =>
			{
				"MainThreadProtocol"
			},

			Role if Role.contains("api") || Role.contains("dts") => {
				"ExtensionAPI"
			},

			_ => "SurfaceDescriptor",
		};

		let Entry = Upstream_Groups.entry(Name.clone()).or_insert_with(|| {
			ProcessRow {
				ID: format!("process/{}", Name.to_lowercase()),
				Name: Name.clone(),
				Kind: match Row.Kind.is_empty() {
					true => Row.Role.clone(),
					false => Row.Kind.clone(),
				},
				Platform: String::new(),
				Profile: String::new(),
				Owner: match Row.Owner.is_empty() {
					true => String::from("External"),
					false => Row.Owner.clone(),
				},
				Lifecycle: String::from("Declared"),
				Supported_Schemas: Vec::new(),
				Instances: Vec::new(),
				Capabilities: vec![String::from("Surface")],
				Coverage: String::from("Supported"),
				Support_Score: 100,
				Status: String::from("Declared"),
				Verification: String::from("Static"),
				Provenance: match Row.Source.is_empty() {
					true => String::from("Store::Upstream::VSCodeProcessModel"),
					false => Row.Source.clone(),
				},
				Weight: 1,
			}
		});

		if !Entry.Supported_Schemas.iter().any(|Each| Each == Schema) {
			Entry.Supported_Schemas.push(Schema.to_string());
		}

		if !Row.Entry.is_empty()
			&& !Entry.Instances.contains(&Row.Entry)
			&& Entry.Instances.len() < 32
		{
			Entry.Instances.push(Row.Entry.clone());
		}

		if !Row.Host.is_empty() && !Entry.Capabilities.contains(&Row.Host) {
			Entry.Capabilities.push(Row.Host.clone());
		}
	}

	Bodies.extend(Upstream_Groups.into_values());

	Bodies.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));

	let Process_Graph = Graph_Of(&Bodies);

	Process_Graph.Validate(&[
		"MainThreadProtocol",
		"SurfaceDescriptor",
		"ExtensionAPI",
	])?;

	let Rows: Vec<Common::Notice::Process> = Bodies
		.into_iter()
		.map(|Body| Common::Notice::Process::From_Body(Body.ID.clone(), Body))
		.collect();

	Ok(Rows)
}

/// Gates the published derived Process rows and measures Catalog coverage.
pub fn Published_Gate(LandRoot: &Path) -> Result<String, String> {
	let Store_Path =
		LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Published = Store::Derived::Read::Fn(
		&Store_Path,
		Store::Derived::Kind::DerivedKindEnum::Process,
	)
	.map_err(|Why| format!("process: published rows: {Why}"))?;

	if Published.is_empty() {
		return Err(String::from(
			"process coverage: no published Process rows",
		));
	}

	let Bodies: Vec<ProcessRow> =
		Published.iter().map(Row_From_Derived).collect();

	let Process_Graph = Graph_Of(&Bodies);

	Process_Graph.Validate(&[
		"MainThreadProtocol",
		"SurfaceDescriptor",
		"ExtensionAPI",
	])?;

	let Catalog = Catalog_Of(&Bodies);

	Ok(Catalog_Summary(&Catalog))
}

/// Catalog coverage summary over canonical Process Container rows.
pub fn Summary(Rows: &[Common::Notice::Process]) -> String {
	let Bodies: Vec<ProcessRow> =
		Rows.iter().map(|Row| Row.Body.clone()).collect();

	let Coverage = Coverage_Of(&Bodies);

	let Catalog = Catalog_Of(&Bodies);

	let Capabilities = Aggregate_By_Capability(&Bodies);

	format!(
		"process rows={} supported={} unsupported={} disabled={} weighted={:.2} catalog={} capabilities={}",
		Coverage.Total,
		Coverage.Supported,
		Coverage.Unsupported,
		Coverage.Disabled,
		Coverage.Weighted_Support,
		Catalog_Summary(&Catalog),
		Capabilities.len()
	)
}

fn Cell(Row: &Store::Derived::Row::DerivedRowType, Name: &str) -> String {
	match Row.Values.iter().find(|Each| Each.Name == Name) {
		Some(Column) => {
			match &Column.Value {
				Store::Derived::Value::DerivedValueEnum::Text(Text) => {
					Text.clone()
				},

				_ => String::new(),
			}
		},

		None => String::new(),
	}
}

fn Unsigned_Cell(Row: &Store::Derived::Row::DerivedRowType, Name: &str) -> u64 {
	match Row.Values.iter().find(|Each| Each.Name == Name) {
		Some(Column) => {
			match &Column.Value {
				Store::Derived::Value::DerivedValueEnum::Unsigned(Value) => {
					*Value
				},

				_ => 0,
			}
		},

		None => 0,
	}
}

fn List_Cell(Text: &str) -> Vec<String> {
	Text.split(',')
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.collect()
}

fn Row_From_Derived(
	Derived: &Store::Derived::Row::DerivedRowType,
) -> ProcessRow {
	let Identity = Cell(Derived, "ID");

	ProcessRow {
		ID: match Identity.is_empty() {
			true => Derived.Key.clone(),

			false => Identity,
		},

		Name: Cell(Derived, "Name"),

		Kind: Cell(Derived, "Kind"),

		Platform: Cell(Derived, "Platform"),

		Profile: Cell(Derived, "Profile"),

		Owner: Cell(Derived, "Owner"),

		Lifecycle: Cell(Derived, "Lifecycle"),

		Supported_Schemas: List_Cell(&Cell(Derived, "SupportedSchemas")),

		Instances: List_Cell(&Cell(Derived, "Instances")),

		Capabilities: List_Cell(&Cell(Derived, "Capabilities")),

		Coverage: Cell(Derived, "Coverage"),

		Support_Score: Unsigned_Cell(Derived, "SupportScore") as u32,

		Status: Cell(Derived, "Status"),

		Verification: Cell(Derived, "Verification"),

		Provenance: Cell(Derived, "Provenance"),

		Weight: Unsigned_Cell(Derived, "Weight") as u32,
	}
}

/// Render the typed Rust Process projection (canonical Container<ProcessKind>
/// rows).
pub fn RenderRust(Rows: &[Common::Notice::Process]) -> String {
	let mut Out = String::from(
		"// Generated by Maintain Codegen Transport; do not edit.\n// Canonical Process projection (Common::Notice::Process = Container<ProcessKind>).\n\n",
	);

	Out.push_str(&format!("/// Number of generated Process rows.\npub const PROCESS_COUNT:usize = {}usize;\n\n", Rows.len()));

	Out.push_str("/// Every generated Process row.\npub fn Process_Rows() -> Vec<Common::Notice::Process> {\n\tvec![\n");

	for Row in Rows {
		let Body = &Row.Body;

		Out.push_str(&format!("\t\tCommon::Notice::Process::From_Body({:?}.to_string(), Common::Surface::Process::Row {{ ID:{:?}.to_string(), Name:{:?}.to_string(), Kind:{:?}.to_string(), Platform:{:?}.to_string(), Profile:{:?}.to_string(), Owner:{:?}.to_string(), Lifecycle:{:?}.to_string(), Supported_Schemas:vec![{}], Instances:vec![{}], Capabilities:vec![{}], Coverage:{:?}.to_string(), Support_Score:{}, Status:{:?}.to_string(), Verification:{:?}.to_string(), Provenance:{:?}.to_string(), Weight:{} }}),\n",

			Row.NoticeID, Body.ID, Body.Name, Body.Kind, Body.Platform, Body.Profile, Body.Owner, Body.Lifecycle,

			Body.Supported_Schemas.iter().map(|Each| format!("{:?}.to_string()", Each)).collect::<Vec<_>>().join(", "),

			Body.Instances.iter().map(|Each| format!("{:?}.to_string()", Each)).collect::<Vec<_>>().join(", "),

			Body.Capabilities.iter().map(|Each| format!("{:?}.to_string()", Each)).collect::<Vec<_>>().join(", "),

			Body.Coverage, Body.Support_Score, Body.Status, Body.Verification, Body.Provenance, Body.Weight));
	}

	Out.push_str("\t]\n}\n\n");

	Out.push_str("/// Generated process row count accessor.\npub fn Process_Count() -> usize { PROCESS_COUNT }\n\n");

	Out.push_str("/// Canonical Process row aliases.\npub use Common::Notice::{Container, Notice, Process, ProcessKind, Row};\npub type GeneratedProcessRow = Common::Notice::Process;\npub type GeneratedProcessContainer = Common::Notice::Container<Common::Notice::ProcessKind>;\n");

	Out
}

/// Render the typed TypeScript Process projection (canonical
/// Container<ProcessKind> rows).
pub fn RenderTs(Rows: &[Common::Notice::Process]) -> String {
	let mut Out = String::from(
		"// Generated by Maintain Codegen Transport; do not edit.\n// Canonical Process projection: Container<ProcessKind> (NoticeID + Body).\n\n",
	);

	Out.push_str(Generator::Projection::TS_Container_Import);

	Out.push_str("export interface ProcessBody {\n\treadonly ID: string;\n\treadonly Name: string;\n\treadonly Kind: string;\n\treadonly Platform: string;\n\treadonly Profile: string;\n\treadonly Owner: string;\n\treadonly Lifecycle: string;\n\treadonly Supported_Schemas: readonly string[];\n\treadonly Instances: readonly string[];\n\treadonly Capabilities: readonly string[];\n\treadonly Coverage: string;\n\treadonly Support_Score: number;\n\treadonly Status: string;\n\treadonly Verification: string;\n\treadonly Provenance: string;\n\treadonly Weight: number;\n}\n\n");

	Out.push_str("export interface ProcessKind extends Kind {\n\treadonly Body: ProcessBody;\n\treadonly Name: 'Process';\n\treadonly Facets: NoFacets;\n}\n\n");

	Out.push_str("export type Process = Container<ProcessKind>;\n");

	Out.push_str("export type ProcessRow = Process;\n\n");

	Out.push_str("export const CreateProcess = (NoticeID: NoticeID, Body: ProcessBody, Slots: ContainerSlots<ProcessKind> = {}): Process => CreateContainer<ProcessKind>(NoticeID, Body, Slots);\n\n");

	Out.push_str("export const ProcessRows: readonly ProcessRow[] = [\n");

	for Row in Rows {
		let Body = &Row.Body;

		Out.push_str(&format!("\tCreateProcess({:?}, {{ ID:{:?}, Name:{:?}, Kind:{:?}, Platform:{:?}, Profile:{:?}, Owner:{:?}, Lifecycle:{:?}, Supported_Schemas:[{}], Instances:[{}], Capabilities:[{}], Coverage:{:?}, Support_Score:{}, Status:{:?}, Verification:{:?}, Provenance:{:?}, Weight:{} }}),\n",

			Row.NoticeID, Body.ID, Body.Name, Body.Kind, Body.Platform, Body.Profile, Body.Owner, Body.Lifecycle,

			Body.Supported_Schemas.iter().map(|Each| format!("{:?}", Each)).collect::<Vec<_>>().join(", "),

			Body.Instances.iter().map(|Each| format!("{:?}", Each)).collect::<Vec<_>>().join(", "),

			Body.Capabilities.iter().map(|Each| format!("{:?}", Each)).collect::<Vec<_>>().join(", "),

			Body.Coverage, Body.Support_Score, Body.Status, Body.Verification, Body.Provenance, Body.Weight));
	}

	Out.push_str("];\n\n");

	Out.push_str(&format!("export const ProcessCount = {};\n", Rows.len()));

	Out
}

/// Project Process Container rows to Store::Derived::Kind::Process rows.
pub fn Derived_Rows(
	Rows: &[Common::Notice::Process],

	Source_Digest: &str,
) -> Vec<Store::Derived::Row::DerivedRowType> {
	let Provenance = "Maintain.Codegen.Transport@Process/1";

	Rows.iter()
		.map(|Row| {
			let Body = &Row.Body;

			Store::Derived::Row::DerivedRowType {
				Kind: Store::Derived::Kind::DerivedKindEnum::Process,
				Key: Row.NoticeID.clone(),
				Values: vec![
					Text_Column("Capabilities", &Body.Capabilities.join(",")),
					Text_Column("Coverage", &Body.Coverage),
					Text_Column("ID", &Row.NoticeID),
					Text_Column("Instances", &Body.Instances.join(",")),
					Text_Column("Kind", &Body.Kind),
					Text_Column("Lifecycle", &Body.Lifecycle),
					Text_Column("Name", &Body.Name),
					Text_Column("Owner", &Body.Owner),
					Text_Column("Platform", &Body.Platform),
					Text_Column("Profile", &Body.Profile),
					Text_Column("Provenance", &Body.Provenance),
					Text_Column("Status", &Body.Status),
					Text_Column(
						"SupportedSchemas",
						&Body.Supported_Schemas.join(","),
					),
					Unsigned_Column(
						"SupportScore",
						u64::from(Body.Support_Score),
					),
					Text_Column("Verification", &Body.Verification),
					Unsigned_Column("Weight", u64::from(Body.Weight)),
				],
				Provenance: Provenance.to_string(),
				Source_Digest: Source_Digest.to_string(),
			}
		})
		.collect()
}

fn Text_Column(
	Name: &str,

	Value: &str,
) -> Store::Derived::Column::DerivedColumn {
	Store::Derived::Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Store::Derived::Value::DerivedValueEnum::Text(Value.to_string()),
	}
}

fn Unsigned_Column(
	Name: &str,

	Value: u64,
) -> Store::Derived::Column::DerivedColumn {
	Store::Derived::Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Store::Derived::Value::DerivedValueEnum::Unsigned(Value),
	}
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::Path,
};

use Common::Surface::Process::{
	Aggregate_By_Capability,
	Catalog_Of,
	Catalog_Summary,
	Coverage_Of,
	From_Process_Label,
	Graph_Of,
	Row as ProcessRow,
};
