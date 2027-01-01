//! # Template::Model: the values one Element's template is fed
//!
//! ## Contract
//!
//! - `TemplateCoreModelRow`: the owned strings one Element's template receives: `Element`,
//!   `Name`, `URL` and `Emoji`.
//! - `MUST` own every field as `String`, so the model crosses into the render
//!   without borrowing (mechanism: field types).
//!
//! ## Limits
//!
//! - Does not validate or normalise the values; the caller fills them.
//! - Does not carry a slot no template reads; a field is added here when a
//!   template needs it.
//! - Nothing at this level: declaration file; `Run` fills the struct and
//!   `Registry` feeds it to each template.

/// The values one Element's template is fed.
#[derive(Debug, Clone)]
pub struct TemplateCoreModelRow {

	/// The Element directory name, e.g. `Air`.
	pub Element: String,

	/// The display name the index links, e.g. `Air`.
	pub Name: String,

	/// The repository URL the index links to.
	pub URL: String,

	/// The emoji the Element's template declares.
	pub Emoji: String,
}

/// Validates one TemplateCoreModelRow row: Name is required.
pub fn Validate_TemplateCoreModelRow(
	Body: &TemplateCoreModelRow,
) -> Result<(), String> {

	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"TemplateCoreTemplateCoreModelRow: Name is required",
		));
	}

	Ok(())
}

// Canonical TemplateCoreTemplateCoreModelRow Container kind (`Body = TemplateCoreModelRow`).
Carrier::Define_Container_Kind!(
	TemplateCoreModelRowKind,

	"TemplateCoreTemplateCoreModelRow",

	TemplateCoreModelRow,

	Columns = ["Element", "Name", "URL", "Emoji"],

	Validate = Validate_TemplateCoreModelRow
);

/// Canonical Container row for one TemplateCoreModelRow.
pub type TemplateCoreModelRowContainer = Carrier::Row<TemplateCoreModelRowKind>;

impl TemplateCoreModelRow {

	/// Wraps this TemplateCoreModelRow row as one canonical Container row.
	pub fn As_Container(&self) -> TemplateCoreModelRowContainer {
		TemplateCoreModelRowContainer::From_Body(
			format!("TemplateCoreTemplateCoreModelRow:{}", self.Name),

			self.clone(),
		)
	}
}
