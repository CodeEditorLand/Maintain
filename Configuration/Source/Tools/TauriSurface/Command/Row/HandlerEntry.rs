//! # Tools::TauriSurface::Command::Row::HandlerEntry: one entry of a `generate_handler![...]` block.
//!
//! ## Contract
//!
//! - `Struct`: One entry of a `generate_handler![...]` block.
//! - `Fn`: validates one row body (wired through
//!   `Common::Define_Notice_Kind!`).
//! - `Type`: the canonical `HandlerEntryKind` Container row; `As_Container`
//!   wraps the body.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// One entry of a `generate_handler![...]` block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The Rust function name (last path segment).
	pub Fn_Name: String,

	/// The full Rust path with whitespace removed.
	pub Path: String,

	/// Feature names of preceding `#[cfg(feature = "...")]` attributes.
	pub Cfg: Vec<String>,
}

/// Validates one HandlerEntry row: Path is required.
pub fn Fn(Body: &Struct) -> Result<(), String> {
	if Body.Path.trim().is_empty() {
		return Err(String::from(
			"ConfigurationHandlerEntry: Path is required",
		));
	}

	Ok(())
}

// Canonical ConfigurationHandlerEntry Container kind (`Body = Struct`).
Common::Define_Notice_Kind!(
	HandlerEntryKind,
	"ConfigurationHandlerEntry",
	Struct,
	Columns = ["Fn_Name", "Path", "Cfg"],
	Validate = Fn
);

/// Canonical Container row for one HandlerEntry.
pub type Type = Common::Notice::Row<HandlerEntryKind>;

impl Struct {
	/// Wraps this HandlerEntry row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(
			format!("ConfigurationHandlerEntry:{}", self.Path),
			self.clone(),
		)
	}
}
