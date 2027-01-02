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
