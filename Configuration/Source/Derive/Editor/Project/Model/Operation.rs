//! # Derive::Editor::Project::Model::Operation: One member of the selected type.
//!
//! ## Contract
//!
//! - `Struct`: One member of the selected type.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Project::Model`; the parent module owns the shared contract.

/// One member of the selected type.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Struct {
	/// The member name, in upstream spelling.
	pub Name:String,

	/// Where the member sits in its source.
	pub Span:Span,

	/// Whether the consumer emits it as an associated function or a
	/// method.
	pub Kind:OperationKind,

	/// The parameters, in source order.
	pub Parameter:Vec<Parameter>,

	/// The projected return type.
	pub Return:String,

	/// The lowered body, or `None` when `Unsupported` says why not.
	pub Body:Option<Vec<Instruction>>,

	/// The operation's type parameters, in source order.
	///
	/// The source states them and states no bounds, so the consumer emits them
	/// and invents nothing. A name here is a name the consumer may spell as a
	/// Rust generic.
	#[serde(default)]
	pub TypeParameter:Vec<String>,

	/// The base type this operation is inherited from, when it is.
	///
	/// An inherited instance operation is not copied: the consumer emits one
	/// forwarding function that builds the base value from the flattened
	/// fields and calls the base's own realisation. A copy would duplicate
	/// behaviour and let the two drift.
	#[serde(default)]
	pub Delegate:Option<String>,

	/// Why this member was not lowered. Never set beside a body.
	pub Unsupported:Option<String>,
}

use serde::{Deserialize, Serialize};

use crate::Derive::Editor::Project::Contract::Span::Struct as Span;

use crate::Derive::Editor::Project::Model::Parameter::Struct as Parameter;

use crate::Derive::Editor::Project::Model::OperationKind::Enum as OperationKind;

use crate::Derive::Editor::Project::Expression::Instruction::Enum as Instruction;
