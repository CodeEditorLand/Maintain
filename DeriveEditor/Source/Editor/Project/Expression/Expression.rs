//! # DeriveEditor::Editor::Project::Expression::Expression: One lowered expression.
//!
//! ## Contract
//!
//! - `ExpressionExpression`: One lowered expression.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Expression`; the parent module
//!   owns the shared contract.

/// One lowered expression.
///
/// Every variant is a node the consumer has a lowering for. A construct
/// the producer could not express never reaches here: it becomes an
/// `Unsupported` reason on its member instead.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "Kind")]
pub enum ExpressionExpression {
	/// Read a field from a value: `target.name`.
	Member {
		/// The value the field is read from.
		Target: Box<ExpressionExpression>,

		/// The field name, in upstream spelling.
		Name: String,
	},

	/// Read a parameter or a local bound earlier in the block.
	Local {
		/// The name, in upstream spelling.
		Name: String,
	},

	/// The receiver of an instance operation.
	This,

	/// A boolean constant.
	Boolean {
		/// The constant's value.
		Value: bool,
	},

	/// A numeric constant.
	Number {
		/// The constant's value, exactly as the source wrote it.
		Value: i64,
	},

	/// The absent value: `null` or `undefined`.
	Null,

	/// A string constant.
	Text {
		/// The constant's value, exactly as the source wrote it.
		Value: String,
	},

	/// Join two values as text.
	///
	/// JavaScript's `+` is this whenever an operand is a string, and the
	/// consumer lowers it to one formatting call so a number and a string
	/// join without the projection inventing a conversion per operand.
	Concat {
		/// The left operand.
		Left: Box<ExpressionExpression>,

		/// The right operand.
		Right: Box<ExpressionExpression>,
	},

	/// Build a record from named fields.
	Record {
		/// The fields, in source order.
		Field: Vec<RecordField>,
	},

	/// Arithmetic on two numbers: `+`, `-` or `*` in the signed or unsigned
	/// domain.
	///
	/// String `+` becomes `Concat` instead. `/` is not here: JavaScript
	/// division is floating point and an integer lowering would silently
	/// disagree.
	Arithmetic {
		/// Which operation.
		Operator: Arithmetic,

		/// The left operand.
		Left: Box<ExpressionExpression>,

		/// The right operand.
		Right: Box<ExpressionExpression>,
	},

	/// Coerce a number to a signed 32-bit integer: `value | 0`.
	///
	/// For a value in the `U32` or `Number` domain this is exactly
	/// JavaScript's `ToInt32`, which is why the consumer can lower it to
	/// `as i32` rather than reimplementing the coercion.
	Int32Coerce {
		/// The coerced value.
		Value: Box<ExpressionExpression>,
	},

	/// `!value` over a boolean.
	Not {
		/// The negated value.
		Value: Box<ExpressionExpression>,
	},

	/// `!value` over a value that may be absent: `value.is_none()`.
	///
	/// TypeScript's `!` is truthiness, and on a nullable value that is exactly
	/// "is it absent". A separate node keeps the two meanings from being
	/// confused in the consumer.
	IsNone {
		/// The tested value.
		Value: Box<ExpressionExpression>,
	},

	/// `Some(value)`, when a non-optional value reaches an optional parameter.
	Some {
		/// The wrapped value.
		Value: Box<ExpressionExpression>,
	},

	/// Read a field through a presence check: `value.as_ref().unwrap().name`.
	///
	/// The unwrap is guarded by the source's own short-circuit: every such read
	/// in the vocabulary follows an `is_none()` test on the same value in the
	/// same `&&` chain.
	Narrowed {
		/// The optional value being narrowed.
		Value: Box<ExpressionExpression>,

		/// The field read after the check.
		Name: String,
	},

	/// The element count of an array: `target.length`.
	///
	/// Its own variant rather than a `Member`, because it is not a field: the
	/// consumer must reach the count through the container's own operation, and
	/// the projected type says so.
	Length {
		/// The array whose count is read.
		Target: Box<ExpressionExpression>,
	},

	/// Invoke a value: `callee(argument, ..)`.
	///
	/// Distinct from `Call`, which names a type's operation, and from `Method`,
	/// which names the receiver's. A local holding a callback is neither, and
	/// spelling it as either would produce a call to something that does not
	/// exist.
	Invoke {
		/// The value being called.
		Callee: Box<ExpressionExpression>,

		/// The arguments, in source order.
		Argument: Vec<ExpressionExpression>,
	},

	/// A closure value: `(v) => body`.
	///
	/// The consumer spells it `Box::new(move |v| body)`, matching the
	/// `Box<dyn Fn>` representation a callback parameter already has. A lambda
	/// is a value, so it must be storable and returnable - which is why it is
	/// boxed rather than left as a bare closure.
	Lambda {
		/// The parameter name, in upstream spelling.
		Parameter: String,

		/// The parameter's projected type, when the source states one.
		Type: Option<String>,

		/// The body, lowered with the parameter in scope.
		Body: Box<ExpressionExpression>,
	},

	/// Compare two expressions.
	Compare {
		/// Which comparison.
		Operator: Comparison,

		/// The left operand.
		Left: Box<ExpressionExpression>,

		/// The right operand.
		Right: Box<ExpressionExpression>,
	},

	/// Combine two booleans.
	Logic {
		/// Which connective.
		Operator: Logic,

		/// The left operand.
		Left: Box<ExpressionExpression>,

		/// The right operand.
		Right: Box<ExpressionExpression>,
	},

	/// Invoke one realised operation of this projection.
	Call {
		/// The type that declares it.
		Target: String,

		/// The operation name, in upstream spelling.
		Method: String,

		/// The arguments, in source order.
		Argument: Vec<ExpressionExpression>,
	},

	/// Invoke a realised instance operation on the receiver: `this.name(..)`.
	Method {
		/// The operation name, in upstream spelling.
		Name: String,

		/// The arguments, in source order.
		Argument: Vec<ExpressionExpression>,
	},

	/// Call one qualified intrinsic the vocabulary names.
	Intrinsic {
		/// Which intrinsic.
		Intrinsic: Intrinsic,

		/// The arguments, in source order.
		Argument: Vec<ExpressionExpression>,
	},

	/// Construct a carried type from its fields: `new Type(..)`.
	///
	/// The arguments map onto the projected field order, because that is the
	/// only mapping the projection can prove: the upstream constructor assigns
	/// its parameters to fields in declaration order, and a constructor that
	/// does anything else is refused rather than assumed.
	Construct {
		/// The type being constructed.
		Type: String,

		/// The field values, in the projected field order.
		Argument: Vec<ExpressionExpression>,
	},
}

use serde::{Deserialize, Serialize};

use crate::Editor::Project::{
	Expression::{
		Arithmetic::ExpressionArithmetic as Arithmetic,
		Comparison::ExpressionComparison as Comparison,
		Intrinsic::ExpressionIntrinsic as Intrinsic,
		Logic::ExpressionLogic as Logic,
	},
	Model::{
		Field::ModelField as Field,
		Parameter::ModelParameter as Parameter,
		RecordField::ModelRecordField as RecordField,
		Type::ProjectModelRow as Type,
	},
};
