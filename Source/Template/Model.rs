//! # Template::Model: the values one Element's template is fed
//!
//! ## What this is
//!
//! The plain, owned data a template receives: the Element's name, the link
//! the index points at, and the emoji its template declares.
//!
//! ## Why it exists
//!
//! A template is compiled code; the model is the `Send` data it is fed. One
//! struct means every Element's template takes the same shape, so the registry
//! can render any of them without a per-Element adapter.
//!
//! ## What it refuses
//!
//! - A borrowed field: the model crosses into the render, so it owns its
//!   strings.
//! - A field the index does not use yet: a slot is added here when a template
//!   reads it, never speculatively.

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
