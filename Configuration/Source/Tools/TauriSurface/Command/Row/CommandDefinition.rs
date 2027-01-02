//! # Tools::TauriSurface::Command::Row::CommandDefinition: one `#[tauri::command]` definition found in Mountain's sources.
//!
//! ## Contract
//!
//! - `Struct`: One `#[tauri::command]` definition found in Mountain's sources.
//! - `Fn`: validates one row body (wired through
//!   `Common::Define_Notice_Kind!`).
//! - `Type`: the canonical `CommandDefinitionKind` Container row;
//!   `As_Container` wraps the body.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// One `#[tauri::command]` definition found in Mountain's sources.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The Tauri wire name.
	pub Wire: String,

	/// The repo-relative posix path of the defining file.
	pub File: String,
}

/// Validates one CommandDefinition row: File is required.
pub fn Fn(Body: &Struct) -> Result<(), String> {
	if Body.File.trim().is_empty() {
		return Err(String::from(
			"ConfigurationCommandDefinition: File is required",
		));
	}

	Ok(())
}

// Canonical ConfigurationCommandDefinition Container kind (`Body =
// CommandDefinition`).
Common::Define_Notice_Kind!(
	CommandDefinitionKind,
	"ConfigurationCommandDefinition",
	Struct,
	Columns = ["Wire", "File"],
	Validate = Fn
);

/// Canonical Container row for one CommandDefinition.
pub type Type = Common::Notice::Row<CommandDefinitionKind>;

impl Struct {
	/// Wraps this CommandDefinition row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(
			format!("ConfigurationCommandDefinition:{}", self.File),
			self.clone(),
		)
	}
}
