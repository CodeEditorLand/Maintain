//! # Derive::Editor::Project::Model::Parameter: One operation parameter.
//!
//! ## Contract
//!
//! - `Struct`: One operation parameter.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Project::Model`; the parent module owns the shared contract.

use serde::{Deserialize, Serialize};

use crate::Derive::Editor::Project::Model::Type::Struct as Type;

use crate::Derive::Editor::Project::Expression::Expression::Enum as Expression;

/// One operation parameter.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Struct {
	/// The parameter name, in upstream spelling.
	pub Name:String,

	/// The projected type, resolved by `Extract`.
	pub Type:String,

	/// The upstream default, when the parameter has one.
	///
	/// Rust has no default arguments, so the consumer emits the full-arity
	/// function plus one companion that supplies every default at once. A
	/// partial call is not representable, and the producer records that as
	/// an assumption rather than inventing an overload set.
	pub Default:Option<Expression>,

	/// Whether the body writes to it, so the binding must be `mut`.
	///
	/// The consumer never sees the body, so it cannot decide this itself - and
	/// a parameter that is never written must not be declared mutable, which
	/// would be a warning the source does not earn.
	#[serde(default)]
	pub Mutable:bool,
}
