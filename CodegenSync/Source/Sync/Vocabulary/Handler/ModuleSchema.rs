//! # CodegenSync::Sync::Vocabulary::Handler::ModuleSchema: derived handler-module rows as Container/Notice rows
//!
//! ## Contract
//!
//! - `Row`: typed module row (Module, Wire, Role, Evidence, Owner).
//! - `HandlerModuleSchema`: canonical `Common::Notice::Kind` subject with typed
//!   body `Row`, declared columns and `Validate`.
//! - `Rows(Handlers, Evidence) -> Vec<Row>`: one row per derived ARRT handler
//!   module (module path, wire, role `Handler`, Descriptor evidence/source and
//!   owner `Mountain`); `Instances` wraps them as
//!   `Common::Notice::Row<HandlerModuleSchema>`.
//! - Refuses an incomplete row (mechanism: `Notice::Kind::Validate`).
//!
//! ## Limits
//!
//! - Derived projection only; the wire pins come from
//!   `DeriveHandler::Handler::Extract::Record::Dispatch` (Common Descriptor
//!   handler targets) and the vocabulary/channel table, never a hand table.

/// Typed handler-module row.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Row {
	/// Handler-tree module path.
	pub Module: String,

	/// Exact IPC wire.
	pub Wire: String,

	/// Row role (`Handler`).
	pub Role: String,

	/// Source fact the wire came from (Descriptor handler target or vocabulary/channel).
	pub Evidence: String,

	/// Owning plane.
	pub Owner: String,
}

/// Validates one derived handler-module row.
fn Validate_Row(Row: &Row) -> Result<(), String> {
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

Common::Define_Notice_Kind!(
	HandlerModuleSchema,
	"HandlerModule",
	Row,
	Columns = ["Module", "Wire", "Role", "Evidence", "Owner"],
	Validate = Validate_Row
);

/// One derived row per handler record that carries an ARRT module path.
pub fn Rows(
	Handlers: &[Record::ProjectHandlerRow],

	Evidence: &str,
) -> Vec<Row> {
	Handlers
		.iter()
		.filter(|Each| !Each.Module.is_empty())
		.map(|Each| {
			Row {
				Module: Each.Module.clone(),
				Wire: Each.WireName.clone(),
				Role: String::from("Handler"),
				Evidence: Evidence.to_string(),
				Owner: String::from("Mountain"),
			}
		})
		.collect()
}

/// Validate every derived module row through the Notice kind hook.
pub fn Validate_Rows(Rows: &[Row]) -> Result<(), String> {
	for Row in Rows {
		<HandlerModuleSchema as Common::Notice::Kind>::Validate(Row)?;
	}

	Ok(())
}

/// Wrap every row as the one canonical
/// `Common::Notice::Row<HandlerModuleSchema>`.
pub fn Instances(
	Rows: &[Row],
) -> Vec<Common::Notice::Row<HandlerModuleSchema>> {
	Rows.iter()
		.map(|Each| {
			Common::Notice::Row::<HandlerModuleSchema>::From_Body(
				format!("HandlerModule:{}", Each.Module),
				Each.clone(),
			)
		})
		.collect()
}

use ::DeriveHandler::Handler::Project::Handler as Record;
