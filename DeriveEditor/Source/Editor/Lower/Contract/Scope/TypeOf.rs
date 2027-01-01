//! # DeriveEditor::Editor::Lower::Contract::Scope::TypeOf: The projected type one lowered expression has, if it can be known.
//!
//! ## Contract
//!
//! - `Method `TypeOf``: The projected type one lowered expression has, if it
//!   can be known.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Lower::Contract::Scope`; the parent module
//!   owns the shared contract.

impl ContractScopeRow {

	/// The projected type one lowered expression has, if it can be known.
	pub fn TypeOf(&self, Expression:&Expression) -> Option<String> {
		match Expression {
			crate::Editor::Project::Expression::Expression::ExpressionExpression::Length { .. } => Some("U32".to_string()),

			// The result of invoking a callback is the closure's stated result
			// type, which the parameter already carries.
			crate::Editor::Project::Expression::Expression::ExpressionExpression::Invoke { Callee, .. } => {
				match Callee.as_ref() {
					crate::Editor::Project::Expression::Expression::ExpressionExpression::Local { Name } => {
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

			crate::Editor::Project::Expression::Expression::ExpressionExpression::Number { .. } => Some(Number.to_string()),

			crate::Editor::Project::Expression::Expression::ExpressionExpression::Boolean { .. } => Some("Boolean".to_string()),

			crate::Editor::Project::Expression::Expression::ExpressionExpression::Null => Some("Null".to_string()),

			crate::Editor::Project::Expression::Expression::ExpressionExpression::Int32Coerce { .. } => Some("I32".to_string()),

			crate::Editor::Project::Expression::Expression::ExpressionExpression::This => Some(self.Owner.clone()),

			crate::Editor::Project::Expression::Expression::ExpressionExpression::Local { Name } => self.Name(Name),

			crate::Editor::Project::Expression::Expression::ExpressionExpression::Member { Target, Name } => {
				match Target.as_ref() {
					crate::Editor::Project::Expression::Expression::ExpressionExpression::This => {
						self.Known.get(&self.Owner)?.get(Name).cloned()
					},

					Other => {
						let Target = self.TypeOf(Other)?;

						self.Known.get(&Target)?.get(Name).cloned()
					},
				}
			},

			crate::Editor::Project::Expression::Expression::ExpressionExpression::Arithmetic { Left, Right, .. } => {
				Combine(&self.TypeOf(Left)?, &self.TypeOf(Right)?)
					.ok()
					.map(|Each| Each.to_string())
			},

			crate::Editor::Project::Expression::Expression::ExpressionExpression::Call { Method, .. } => {
				self.Operation.get(Method).cloned()
			},

			crate::Editor::Project::Expression::Expression::ExpressionExpression::Method { Name, .. } => {
				self.Operation.get(Name).cloned()
			},

			crate::Editor::Project::Expression::Expression::ExpressionExpression::Intrinsic { Argument, .. } => {
				// `Math.max(0, x)` has the type the operands agree on: the
				// literal adopts the other operand's domain, so taking the
				// first argument's type would call a `u32` result a plain
				// number and skip the coercion the declared result needs.
				let Left = self.TypeOf(Argument.first()?)?;

				Combine(&Left, &self.TypeOf(Argument.get(1)?)?)
					.ok()
					.map(|Each| Each.to_string())
			},

			crate::Editor::Project::Expression::Expression::ExpressionExpression::Construct { Type, .. } => Some(Type.clone()),

			crate::Editor::Project::Expression::Expression::ExpressionExpression::Text { .. } => Some("String".to_string()),

			crate::Editor::Project::Expression::Expression::ExpressionExpression::Concat { .. } => Some("String".to_string()),

			crate::Editor::Project::Expression::Expression::ExpressionExpression::Record { .. } => Some(self.Owner.clone()),

			crate::Editor::Project::Expression::Expression::ExpressionExpression::Not { .. } | crate::Editor::Project::Expression::Expression::ExpressionExpression::IsNone { .. } => {
				Some("Boolean".to_string())
			},

			crate::Editor::Project::Expression::Expression::ExpressionExpression::Some { Value } => {
				let Inner = self.TypeOf(Value)?;

				Some(format!("Option:{Inner}"))
			},

			crate::Editor::Project::Expression::Expression::ExpressionExpression::Narrowed { Value, Name } => {
				let Inner = self.TypeOf(Value)?;

				let Inner = Inner.strip_prefix("Option:")?.to_string();

				self.Known.get(&Inner)?.get(Name).cloned()
			},

			crate::Editor::Project::Expression::Expression::ExpressionExpression::Compare { .. } | crate::Editor::Project::Expression::Expression::ExpressionExpression::Logic { .. } => {
				Some("Boolean".to_string())
			},

			// A closure's projected type is the callback type its consumer
			// expects, `Fn~<parameter>~<result>`. An unstated parameter type is
			// `Any`, matching the scope the body was lowered in, and the body
			// is typed against a scope that knows the parameter.
			crate::Editor::Project::Expression::Expression::ExpressionExpression::Lambda { Parameter, Type, Body } => {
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

use crate::Editor::{
	Lower::{
		Contract::{
			Number::Const as Number,
			Scope::ContractScopeRow,
		},
		Expression::{
			Combine::Fn as Combine,
			Construct::Fn as Construct,
			Record::Fn as Record,
		},
		Operator::Compare::Fn as Compare,
	},
	Project::Expression::{
		Arithmetic::ExpressionArithmetic as Arithmetic,
		Expression::ExpressionExpression as Expression,
		Intrinsic::ExpressionIntrinsic as Intrinsic,
		Logic::ExpressionLogic as Logic,
	},
};
