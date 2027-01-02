//! # Tools::TauriSurface::Mime::MIMERow: one static extension -> media-type row.
//!
//! ## Contract
//!
//! - `Struct`: One static extension -> media-type row.
//! - `Fn`: validates one row body (wired through
//!   `Common::Define_Notice_Kind!`).
//! - `Type`: the canonical `MIMERowKind` Container row; `As_Container` wraps
//!   the body.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// One static extension -> media-type row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Extension without the dot.
	pub Extension: String,

	/// Canonical media type.
	pub MediaType: String,
}

/// Validates one MIMERow row: Extension is required.
pub fn Fn(Body: &Struct) -> Result<(), String> {
	if Body.Extension.trim().is_empty() {
		return Err(String::from(
			"ConfigurationMIMERow: Extension is required",
		));
	}

	Ok(())
}

// Canonical ConfigurationMIMERow Container kind (`Body = Struct`).
Common::Define_Notice_Kind!(
	MIMERowKind,
	"ConfigurationMIMERow",
	Struct,
	Columns = ["Extension", "MediaType"],
	Validate = Fn
);

/// Canonical Container row for one MIMERow.
pub type Type = Common::Notice::Row<MIMERowKind>;

impl Struct {
	/// Wraps this MIMERow row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(
			format!("ConfigurationMIMERow:{}", self.Extension),
			self.clone(),
		)
	}
}
