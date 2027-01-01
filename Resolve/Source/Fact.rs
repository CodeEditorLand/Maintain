//! # Resolve::Fact: the document a producer writes beside its output
//!
//! ## Contract
//!
//! - `ResolveFact`: the document a producer writes beside its output: `Schema` and
//!   `Services`.
//!
//! ## Limits
//!
//! - A plain data shape; `Load::Fn` parses it.

/// The document a producer writes beside its output.
#[derive(Debug, Clone, Deserialize)]
pub struct ResolveFact {

	/// The schema identifier the document declares.
	pub Schema: String,

	/// The services the producer derived; empty when absent.
	#[serde(default)]
	pub Services: Vec<Service::ResolveService>,
}

/// Validates one producer fact document: Schema is required.
pub fn Validate_Fact(Body: &ResolveFact) -> Result<(), String> {

	if Body.Schema.trim().is_empty() {
		return Err(String::from("resolve fact: Schema is required"));
	}

	Ok(())
}

// Canonical resolve-fact Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	FactKind,

	"ResolveFact",

	ResolveFact,

	Columns = ["Schema", "Services"],

	Validate = Validate_Fact
);

/// Canonical Container row for one producer fact document.
pub type FactContainer = Carrier::Row<FactKind>;

impl ResolveFact {

	/// Wraps this fact document as one canonical Container row.
	pub fn As_Container(&self) -> FactContainer {
		FactContainer::From_Body(
			format!("ResolveFact:{}", self.Schema),

			self.clone(),
		)
	}
}

use serde::Deserialize;

use super::Service;
