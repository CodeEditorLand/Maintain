//! # Derive::Editor::Project: the behavioural IR a consumer reads
//!
//! ## What this is
//!
//! The owned, serializable representation of one selected source module:
//! source identity, the selected type, its fields, and one entry per
//! member with either a lowered body or an explicit refusal.
//!
//! ## Why it exists
//!
//! The consumer must never see an OXC arena, a `&str` borrowed from the
//! source text, or a TypeScript node kind. Everything here is owned, and
//! every name is the upstream name, so a reader can find it in the source
//! and the consumer can re-spell it once for itself.
//!
//! The consumer declares its own reading types rather than importing
//! these. That is deliberate: the consumer's build-time closure must stay
//! free of this crate, which depends on OXC, and `Common` - the only
//! crate both sides share - depends on Tauri and Tokio and is far too
//! heavy for a procedural macro. A wire format's contract is its bytes,
//! not a shared Rust type.
//!
//! ## What it refuses
//!
//! - A borrowed field: every `String` here is owned, so a projection outlives
//!   the parse.
//! - A silent omission: a member that could not be lowered keeps its place with
//!   `Unsupported` set to the reason.
//! - A guessed type: a TypeScript `number` reaches the projection as the domain
//!   `Extract` declared, and that declaration is recorded in
//!   `Diagnostic::Note`.
//!
//! Schema index: `Project` declares `Land.BehaviouralIR/0`.

use serde::{Deserialize, Serialize};

/// The schema version this module declares.
pub const SCHEMA:&str = "Land.BehaviouralIR/0";

/// One selected source module, projected.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Projection {
	/// The schema this projection was written as.
	pub Schema:String,

	/// Which source produced it, and the fingerprint that proves it.
	pub Source:SourceIdentity,

	/// The selected types and their operations.
	pub Module:Module,

	/// What the producer could and could not do.
	pub Diagnostic:Diagnostic,
}

/// The identity of the source text one projection was derived from.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct SourceIdentity {
	/// Repository-relative path, so a reader can go and look.
	pub Path:String,

	/// The upstream revision the text was read at.
	pub Revision:String,

	/// Hex SHA-256 of the exact bytes that were parsed.
	pub Fingerprint:String,

	/// How many bytes those were.
	pub Bytes:usize,

	/// The language the parser was told to expect.
	pub Language:String,
}

/// The types one projection selects.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Module {
	/// The selected types, in source order.
	pub Type:Vec<Type>,
}

/// One type the consumer will emit.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Type {
	/// The type name.
	pub Name:String,

	/// The owned fields, in source order.
	pub Field:Vec<Field>,

	/// Every member of the upstream class, lowered or refused.
	pub Operation:Vec<Operation>,
}

/// One owned field.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Field {
	/// The field name, in upstream spelling.
	pub Name:String,

	/// The projected type, resolved by `Extract`, never guessed by the
	/// consumer.
	pub Type:String,
}

/// One operation parameter.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Parameter {
	/// The parameter name, in upstream spelling.
	pub Name:String,

	/// The projected type, resolved by `Extract`.
	pub Type:String,
}

/// Whether an operation is reached through the type or through an instance.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperationKind {
	/// A static member: reached as `Type::name`.
	Static,

	/// An instance member: reached as `value.name()`.
	Instance,
}

/// One member of the selected type.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Operation {
	/// The member name, in upstream spelling.
	pub Name:String,

	/// Whether the consumer emits it as an associated function or a
	/// method.
	pub Kind:OperationKind,

	/// The parameters, in source order.
	pub Parameter:Vec<Parameter>,

	/// The projected return type.
	pub Return:String,

	/// The lowered body, or `None` when `Unsupported` says why not.
	pub Body:Option<Vec<Instruction>>,

	/// Why this member was not lowered. Never set beside a body.
	pub Unsupported:Option<String>,
}

/// One lowered step of an operation body.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "Kind")]
pub enum Instruction {
	/// Return one expression.
	Return {
		/// The returned expression.
		Value:Expression,
	},

	/// Branch on one expression, with both arms lowered.
	If {
		/// The condition.
		Condition:Expression,

		/// The steps taken when the condition holds.
		Then:Vec<Instruction>,

		/// The steps taken when it does not.
		Otherwise:Vec<Instruction>,
	},
}

/// One lowered expression.
///
/// Every variant is a node the consumer has a lowering for. A construct
/// the producer could not express never reaches here: it becomes an
/// `Unsupported` reason on its member instead.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "Kind")]
pub enum Expression {
	/// Read a field from a value: `target.name`.
	Member {
		/// The value the field is read from.
		Target:Box<Expression>,

		/// The field name, in upstream spelling.
		Name:String,
	},

	/// Read one of this operation's parameters.
	Local {
		/// The parameter name, in upstream spelling.
		Name:String,
	},

	/// The receiver of an instance operation.
	This,

	/// A boolean constant.
	Boolean {
		/// The constant's value.
		Value:bool,
	},

	/// Compare two expressions.
	Compare {
		/// Which comparison.
		Operator:Comparison,

		/// The left operand.
		Left:Box<Expression>,

		/// The right operand.
		Right:Box<Expression>,
	},

	/// Combine two booleans.
	Logic {
		/// Which connective.
		Operator:Logic,

		/// The left operand.
		Left:Box<Expression>,

		/// The right operand.
		Right:Box<Expression>,
	},

	/// Invoke one realised operation of this projection.
	Call {
		/// The type that declares it.
		Target:String,

		/// The operation name, in upstream spelling.
		Method:String,

		/// The arguments, in source order.
		Argument:Vec<Expression>,
	},
}

/// A comparison the consumer has a lowering for.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Comparison {
	/// `a < b`
	LessThan,

	/// `a <= b`
	LessThanOrEqual,

	/// `a > b`
	GreaterThan,

	/// `a >= b`
	GreaterThanOrEqual,

	/// `a === b`
	StrictEqual,

	/// `a !== b`
	StrictNotEqual,

	/// `a == b`
	Equal,

	/// `a != b`
	NotEqual,
}

/// A boolean connective the consumer has a lowering for.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Logic {
	/// `a && b`
	And,

	/// `a || b`
	Or,
}

/// What the producer managed to do with one module.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Diagnostic {
	/// How many symbols the producer saw.
	pub Symbol:usize,

	/// How many operations reached a lowered body.
	pub Supported:usize,

	/// How many operations were refused, each with its reason.
	pub Unsupported:usize,

	/// Everything a reader needs to judge the projection, in order.
	pub Note:Vec<String>,
}
