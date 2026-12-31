//! # CodegenSync::Sync::Vocabulary::Handler::ModuleSchema: derived handler-module rows as a Schema + Instance specialization
//!
//! ## Contract
//!
//! - `Row`: typed module row (Module, Wire, Role, Evidence, Owner).
//! - `HandlerModuleSchema`: schema marker implementing
//!   `Common::Surface::Graph::Kind` (`NodeKind::Operation`) and
//!   `Common::Surface::Schema::Schema` with declared columns and `Validate`.
//! - `Rows(Handlers, Evidence) -> Vec<Row>`: one row per derived ARRT handler
//!   module (module path, wire, role `Handler`, evidence/source and owner
//!   `Mountain`); `Instances` wraps them as `Instance<HandlerModuleSchema>`.
//! - Refuses an incomplete row (mechanism: `Schema::Validate`).
//!
//! ## Limits
//!
//! - Derived projection only; the wire pins come from
//!   `DeriveHandler::Handler::Extract::Record::Dispatch` and the vocabulary/
//!   channel table, never a hand table.

/// Typed handler-module row.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Row {
	/// Handler-tree module path.
	pub Module:String,

	/// Exact IPC wire.
	pub Wire:String,

	/// Row role (`Handler`).
	pub Role:String,

	/// Source fact the wire came from (dispatcher path or vocabulary/channel).
	pub Evidence:String,

	/// Owning plane.
	pub Owner:String,
}

/// Schema marker for derived handler-module rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HandlerModuleSchema;

impl Common::Surface::Graph::Kind for HandlerModuleSchema {
	type Row = Row;

	const Kind:Common::Surface::Graph::NodeKind::Enum =
		Common::Surface::Graph::NodeKind::Enum::Operation;
}

impl Common::Surface::Schema::Schema for HandlerModuleSchema {
	type Policy = Common::Surface::Schema::Policy::Struct;

	type Provenance = Common::Surface::Schema::Provenance::Struct;

	const Name:&'static str = "HandlerModule";

	fn Columns() -> &'static [&'static str] {
		&["Module", "Wire", "Role", "Evidence", "Owner"]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.Module.trim().is_empty()
			|| Row.Wire.trim().is_empty()
			|| Row.Role.trim().is_empty()
			|| Row.Evidence.trim().is_empty()
			|| Row.Owner.trim().is_empty()
		{
			return Err(format!(
				"handler-module `{}`: Module, Wire, Role, Evidence and Owner are required",
				Row.Module
			));
		}

		Ok(())
	}
}

/// One derived row per handler record that carries an ARRT module path.
pub fn Rows(Handlers:&[Record::Struct], Evidence:&str) -> Vec<Row> {
	Handlers
		.iter()
		.filter(|Each| !Each.Module.is_empty())
		.map(|Each| Row {
			Module:Each.Module.clone(),
			Wire:Each.WireName.clone(),
			Role:String::from("Handler"),
			Evidence:Evidence.to_string(),
			Owner:String::from("Mountain"),
		})
		.collect()
}

/// Validate every derived module row through the schema hook.
pub fn Validate_Rows(Rows:&[Row]) -> Result<(), String> {
	for Row in Rows {
		<HandlerModuleSchema as Common::Surface::Schema::Schema>::Validate(Row)?;
	}

	Ok(())
}

/// Wrap every row as the one generic `Instance<HandlerModuleSchema>`.
pub fn Instances(Rows:&[Row]) -> Vec<Common::Surface::Schema::Instance<HandlerModuleSchema>> {
	Rows.iter()
		.map(|Each| {
			Common::Surface::Schema::Instance::New(
				format!("HandlerModule:{}", Each.Module),
				Each.clone(),
			)
		})
		.collect()
}

use ::DeriveHandler::Handler::Project::Handler::Struct as Record;
