//! # Tools::TauriSurface::Command::Row::RegisteredCommand: one registered handler resolved to its Tauri wire name.
//!
//! ## Contract
//!
//! - `Struct`: One registered handler resolved to its Tauri wire name.
//! - `Fn`: validates one row body (wired through
//!   `Common::Define_Notice_Kind!`).
//! - `Type`: the canonical `RegisteredCommandKind` Container row;
//!   `As_Container` wraps the body.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// One registered handler resolved to its Tauri wire name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The Rust function name.
	pub Fn_Name: String,

	/// The Tauri wire name (`rename = "..."` wins).
	pub Wire: String,

	/// Feature gates on the registration entry.
	pub Cfg: Vec<String>,

	/// The full Rust path.
	pub Path: String,
}

/// Validates one RegisteredCommand row: Path is required.
pub fn Fn(Body: &Struct) -> Result<(), String> {
	if Body.Path.trim().is_empty() {
		return Err(String::from(
			"ConfigurationRegisteredCommand: Path is required",
		));
	}

	Ok(())
}

// Canonical ConfigurationRegisteredCommand Container kind (`Body =
// RegisteredCommand`).
Common::Define_Notice_Kind!(
	RegisteredCommandKind,
	"ConfigurationRegisteredCommand",
	Struct,
	Columns = ["Fn_Name", "Wire", "Cfg", "Path"],
	Validate = Fn
);

/// Canonical Container row for one RegisteredCommand.
pub type Type = Common::Notice::Row<RegisteredCommandKind>;

impl Struct {
	/// Wraps this RegisteredCommand row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(
			format!("ConfigurationRegisteredCommand:{}", self.Path),
			self.clone(),
		)
	}
}
