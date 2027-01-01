//! # DeriveEditor::Editor::Lower::Statement::Value_: Lower one expression.
//!
//! ## Contract
//!
//! - `Fn`: Lower one expression.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Lower::Statement`; the parent module
//!   owns the shared contract.

/// Lower one expression.
///
/// # Errors
///
/// Returns a `Refusal` when the expression is outside the vocabulary or an
/// operand type cannot be named in this scope.
pub fn Fn(
	Node: &ast::Expression<'_>,

	Scope: &Scope,
) -> Result<Expression, Refusal> {
	match Node {
		ast::Expression::ParenthesizedExpression(Parenthesized) => {
			Fn(&Parenthesized.expression, Scope)
		},

		ast::Expression::StaticMemberExpression(Member) => {
			let Target = Fn(&Member.object, Scope)?;

			let Name = Member.property.name.as_str().to_string();

			// `length` on an array is its element count, which is exactly what
			// the source means. It is safe and exact: no bound, no copy and no
			// panic, so it needs no refusal.
			match (Name.as_str(), Scope.TypeOf(&Target).as_deref()) {
				("length", Some(Type)) if Type.starts_with("Vec<") => {
					return Ok(crate::Editor::Project::Expression::Expression::ExpressionExpression::Length { Target:Box::new(Target) });
				},

				_ => {},
			}

			// Reading a field of an optional value is a narrowed read: the
			// source has already tested presence in the same `&&` chain, and
			// the consumer's `unwrap` is guarded by that short-circuit.
			match Scope.TypeOf(&Target).as_deref() {
				Some(Type) if Type.starts_with("Option:") => {
					Ok(crate::Editor::Project::Expression::Expression::ExpressionExpression::Narrowed { Name, Value:Box::new(Target) })
				},

				_ => Ok(crate::Editor::Project::Expression::Expression::ExpressionExpression::Member { Name, Target:Box::new(Target) }),
			}
		},

		ast::Expression::Identifier(Identifier) => {
			let Name = Identifier.name.as_str();

			// `undefined` is a value, not a name: it is the absent value, and
			// the vocabulary already spells that as `Null`.
			match Name {
				"undefined" => return Ok(
					crate::Editor::Project::Expression::Expression::ExpressionExpression::Null,
				),

				_ => {},
			}

			match Scope.Known(Name) {
				true => Ok(crate::Editor::Project::Expression::Expression::ExpressionExpression::Local { Name:Name.to_string() }),

				false => {
					Err(Refusal::New(format!(
						"`{Name}` is neither a parameter of this operation \
						 nor a local bound earlier in this block"
					)))
				},
			}
		},

		ast::Expression::ThisExpression(_) => {
			Ok(crate::Editor::Project::Expression::Expression::ExpressionExpression::This)
		},

		ast::Expression::BooleanLiteral(Value) => {
			Ok(crate::Editor::Project::Expression::Expression::ExpressionExpression::Boolean {
				Value:Value.value,
			})
		},

		ast::Expression::NullLiteral(_) => {
			Ok(crate::Editor::Project::Expression::Expression::ExpressionExpression::Null)
		},

		ast::Expression::NumericLiteral(Value) => {
			Ok(crate::Editor::Project::Expression::Expression::ExpressionExpression::Number {
				Value:Integer(Value.value)?,
			})
		},

		ast::Expression::StringLiteral(Value) => {
			Ok(crate::Editor::Project::Expression::Expression::ExpressionExpression::Text {
				Value:M!(Value.value.as_str() |> Map(|Each| Each.to_string()) |> Default),
			})
		},

		ast::Expression::ObjectExpression(Object) => Record(Object, Scope),

		ast::Expression::BinaryExpression(Binary) => Binary_(Binary, Scope),

		ast::Expression::LogicalExpression(Logical) => {
			Ok(crate::Editor::Project::Expression::Expression::ExpressionExpression::Logic {
				Left:Box::new(Fn(&Logical.left, Scope)?),

				Operator:Logic_(Logical.operator)?,

				Right:Box::new(Fn(&Logical.right, Scope)?),
			})
		},

		ast::Expression::CallExpression(Call) => Call_(Call, Scope),

		// A lambda is a value: the consumer boxes it, matching the `Box<dyn
		// Fn>` a callback parameter already has. Its parameter is scoped for
		// the body only, and its type comes from the annotation when the source
		// states one - a body that reads the parameter without one refuses,
		// because nothing in the source says what it is.
		ast::Expression::ArrowFunctionExpression(Arrow) => {
			let (Parameter, Type) = match Arrow.params.items.first() {
				Some(Each) => {
					(
						match &Each.pattern {
							ast::BindingPattern::BindingIdentifier(
								Identifier,
							) => Identifier.name.as_str().to_string(),

							_ => {
								return Err(Refusal::New(
								"an arrow function whose parameter is not a \
								 plain name is outside the vocabulary"
									.to_string(),
							));
							},
						},

						Each.type_annotation.as_deref().and_then(|Each| {
							match &Each.type_annotation {
								ast::TSType::TSNumberKeyword(_) => {
									Some("U32".to_string())
								},

								ast::TSType::TSBooleanKeyword(_) => {
									Some("Boolean".to_string())
								},

								ast::TSType::TSStringKeyword(_) => {
									Some("String".to_string())
								},

								// A named or generic annotation is not resolved
								// here: the lowering pass has no type graph,
								// and guessing one is how a wrong type gets in.
								// The body then refuses if it reads the
								// parameter.
								_ => None,
							}
						}),
					)
				},

				None => {
					return Err(Refusal::New(
						"an arrow function without a parameter is outside the \
						 vocabulary"
							.to_string(),
					));
				},
			};

			let mut Working = Scope.clone();

			Working.Parameter.insert(
				Parameter.clone(),

				Type.clone().unwrap_or_else(|| "Any".to_string()),
			);

			// 0.162 made the arrow body an enum: the block form is a
			// `FunctionBody` variant, and an expression body is the inherited
			// expression variants. Only the block form was accepted before,
			// so only it is accepted here.
			let Body = match &Arrow.body {
				ast::ArrowFunctionBody::FunctionBody(Function) => {
					match Function.statements.first() {
						Some(ast::Statement::ExpressionStatement(
							Expression,
						)) => Fn(&Expression.expression, &Working)?,

						_ => {
							return Err(Refusal::New(
								"an arrow function with a block body is \
								 outside the vocabulary"
									.to_string(),
							));
						},
					}
				},

				_ => {
					return Err(Refusal::New(
						"an arrow function with a block body is outside the \
						 vocabulary"
							.to_string(),
					));
				},
			};

			Ok(crate::Editor::Project::Expression::Expression::ExpressionExpression::Lambda {
				Body:Box::new(Body),
				Parameter,
				Type,
			})
		},

		ast::Expression::TemplateLiteral(Template) => {
			Template_(Template, Scope)
		},

		ast::Expression::UnaryExpression(Unary) => Unary_(Unary, Scope),

		ast::Expression::NewExpression(New) => Construct(New, Scope),

		_ => {
			Err(Refusal::New(
				"an expression other than a member, a name, `this`, a \
				 boolean, an integer, a comparison, a connective, an \
				 arithmetic operation, `| 0`, `Math.max`, `new Type(..)` or a \
				 realised call is outside the P0 vocabulary",
			))
		},
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Editor::{
	Lower::{
		Contract::{
			Number::Const as Number,
			Refusal::ContractRefusal as Refusal,
			Scope::ContractScopeRow as Scope,
		},
		Expression::{
			Binary_::Fn as Binary_,
			Construct::Fn as Construct,
			Record::Fn as Record,
			Template_::Fn as Template_,
			Unary_::Fn as Unary_,
		},
		Operator::{
			Call_::Fn as Call_,
			Integer::Fn as Integer,
			Logic_::Fn as Logic_,
		},
	},
	Project::Expression::{
		Expression::ExpressionExpression as Expression,
		Logic::ExpressionLogic as Logic,
	},
};
