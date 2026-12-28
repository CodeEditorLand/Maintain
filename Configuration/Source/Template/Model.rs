//! # Template::Model: the values one Element's template is fed
//!
//! ## Contract
//!
//! - `Struct`: the owned strings one Element's template receives: `Element`,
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
pub struct Struct {

	/// The Element directory name, e.g. `Air`.
	pub Element:String,

	/// The display name the index links, e.g. `Air`.
	pub Name:String,

	/// The repository URL the index links to.
	pub URL:String,

	/// The emoji the Element's template declares.
	pub Emoji:String,
}
