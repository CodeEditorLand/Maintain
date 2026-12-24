//! # Derive::Editor::Lower::Contract::Scope::TypeOf: The projected type one lowered expression has, if it can be known.
//!
//! ## Contract
//!
//! - `Method `TypeOf``: The projected type one lowered expression has, if it can be known.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Lower::Contract::Scope`; the parent module owns the shared contract.

use crate::Derive::Editor::Project::Expression::Arithmetic::Enum as Arithmetic;
use crate::Derive::Editor::Project::Expression::Comparison::Enum as Comparison;
use crate::Derive::Editor::Project::Expression::Expression::Enum as Expression;
use crate::Derive::Editor::Project::Expression::Instruction::Enum as Instruction;
use crate::Derive::Editor::Project::Expression::Intrinsic::Enum as Intrinsic;
use crate::Derive::Editor::Project::Expression::Logic::Enum as Logic;
use crate::Derive::Editor::Project::Model::RecordField::Struct as RecordField;

use crate::Derive::Editor::Lower::Contract::Scope::Struct;

use crate::Derive::Editor::Lower::Contract::Number::Const as Number;

use crate::Derive::Editor::Lower::Expression::Combine::Fn as Combine;

use crate::Derive::Editor::Lower::Expression::Construct::Fn as Construct;

use crate::Derive::Editor::Lower::Expression::Record::Fn as Record;

use crate::Derive::Editor::Lower::Operator::Compare::Fn as Compare;

impl Struct {
	/// The projected type one lowered expression has, if it can be known.
	pub(crate) fn TypeOf(&self, Expression:&Expression) -> Option<String> {
		match Expression {
			crate::Derive::Editor::Project::Expression::Expression::Enum::Length { .. } => Some("U32".to_string()),

			// The result of invoking a callback is the closure's stated result
			// type, which the parameter already carries.
			crate::Derive::Editor::Project::Expression::Expression::Enum::Invoke { Callee, .. } => {
				match Callee.as_ref() {
					crate::Derive::Editor::Project::Expression::Expression::Enum::Local { Name } => {
						match self.Parameter.get(Name) {
							Some(Type) => {
								Type.strip_prefix("Fn~")
									.and_then(|Each| Each.rsplit_once('~'))
									.map(|(_, Result)| Result.to_string())
							},

							None => None,
						}
					},

					_ => None,
				}
			},

			crate::Derive::Editor::Project::Expression::Expression::Enum::Number { .. } => Some(Number.to_string()),

			crate::Derive::Editor::Project::Expression::Expression::Enum::Boolean { .. } => Some("Boolean".to_string()),

			crate::Derive::Editor::Project::Expression::Expression::Enum::Null => Some("Null".to_string()),

			crate::Derive::Editor::Project::Expression::Expression::Enum::Int32Coerce { .. } => Some("I32".to_string()),

			crate::Derive::Editor::Project::Expression::Expression::Enum::This => Some(self.Owner.clone()),

			crate::Derive::Editor::Project::Expression::Expression::Enum::Local { Name } => self.Name(Name),

			crate::Derive::Editor::Project::Expression::Expression::Enum::Member { Target, Name } => {
				match Target.as_ref() {
					crate::Derive::Editor::Project::Expression::Expression::Enum::This => {
						self.Known.get(&self.Owner)?.get(Name).cloned()
					},

					Other => {
						let Target = self.TypeOf(Other)?;

						self.Known.get(&Target)?.get(Name).cloned()
					},
				}
			},

			crate::Derive::Editor::Project::Expression::Expression::Enum::Arithmetic { Left, Right, .. } => {
				Combine(&self.TypeOf(Left)?, &self.TypeOf(Right)?)
					.ok()
					.map(|Each| Each.to_string())
			},

			crate::Derive::Editor::Project::Expression::Expression::Enum::Call { Method, .. } => {
				self.Operation.get(Method).cloned()
			},

			crate::Derive::Editor::Project::Expression::Expression::Enum::Method { Name, .. } => {
				self.Operation.get(Name).cloned()
			},

			crate::Derive::Editor::Project::Expression::Expression::Enum::Intrinsic { Argument, .. } => {
				// `Math.max(0, x)` has the type the operands agree on: the
				// literal adopts the other operand's domain, so taking the
				// first argument's type would call a `u32` result a plain
				// number and skip the coercion the declared result needs.
				let Left = self.TypeOf(Argument.first()?)?;

				Combine(&Left, &self.TypeOf(Argument.get(1)?)?)
					.ok()
					.map(|Each| Each.to_string())
			},

			crate::Derive::Editor::Project::Expression::Expression::Enum::Construct { Type, .. } => Some(Type.clone()),

			crate::Derive::Editor::Project::Expression::Expression::Enum::Text { .. } => Some("String".to_string()),

			crate::Derive::Editor::Project::Expression::Expression::Enum::Concat { .. } => Some("String".to_string()),

			crate::Derive::Editor::Project::Expression::Expression::Enum::Record { .. } => Some(self.Owner.clone()),

			crate::Derive::Editor::Project::Expression::Expression::Enum::Not { .. } | crate::Derive::Editor::Project::Expression::Expression::Enum::IsNone { .. } => {
				Some("Boolean".to_string())
			},

			crate::Derive::Editor::Project::Expression::Expression::Enum::Some { Value } => {
				let Inner = self.TypeOf(Value)?;

				Some(format!("Option:{Inner}"))
			},

			crate::Derive::Editor::Project::Expression::Expression::Enum::Narrowed { Value, Name } => {
				let Inner = self.TypeOf(Value)?;

				let Inner = Inner.strip_prefix("Option:")?.to_string();

				self.Known.get(&Inner)?.get(Name).cloned()
			},

			crate::Derive::Editor::Project::Expression::Expression::Enum::Compare { .. } | crate::Derive::Editor::Project::Expression::Expression::Enum::Logic { .. } => {
				Some("Boolean".to_string())
			},

			// A closure's projected type is the callback type its consumer
			// expects, `Fn~<parameter>~<result>`. An unstated parameter type is
			// `Any`, matching the scope the body was lowered in, and the body
			// is typed against a scope that knows the parameter.
			crate::Derive::Editor::Project::Expression::Expression::Enum::Lambda { Parameter, Type, Body } => {
				let ParameterType =
					Type.clone().unwrap_or_else(|| "Any".to_string());

				let mut Working = self.clone();

				Working
					.Parameter
					.insert(Parameter.clone(), ParameterType.clone());

				let Product = Working.TypeOf(Body)?;

				Some(format!("Fn~{ParameterType}~{Product}"))
			},
		}
	}
}
