//! # Derive::Editor::Lower: one TypeScript construct into IR, or a refusal
//!
//! ## Contract
//!
//! - `Block(Nodes, Scope) -> Result<Vec<Instruction>, Refusal>`: lowers a
//!   statement list in order, copying the scope so an inner block inherits
//!   names and returns none of its own, and marks a `Let` mutable when a later
//!   statement assigns it.
//! - `One(Node, Scope) -> Result<Vec<Instruction>, Refusal>`: lowers one
//!   statement into zero or more instructions.
//! - `Value_(Node, Scope) -> Result<Expression, Refusal>`: lowers one
//!   expression into an `Expression`.
//! - `Refusal`: the reason one construct was not lowered; `Refusal::New`
//!   constructs one.
//! - `Scope`: the names and types one body may refer to, including parameters,
//!   locals, realised operations, signatures, known types, owner and return
//!   type.
//! - `MUST` lower only the closed vocabulary: `return` (with a value),
//!   `if`/`else`, `while`, `for`, blocks, variable bindings (`const`, `let`,
//!   `var`), assignments and increments to locals declared in the same block,
//!   `push`, member and optional-narrowed access, `length`, parameter and local
//!   reads, `this`, booleans, integers, strings, template literals, object
//!   literals, arrow closures, the eight comparisons, `&&`/`||`, `+`/`-`/`*`,
//!   `| 0`, `Math.max`/`Math.min`, `new Type(..)`, calls to realised static
//!   operations, calls to realised instance operations on the receiver, and
//!   invocation of a callback parameter.
//! - `MUST` refuse an unknown identifier, an unknown callee, `/`, a non-numeric
//!   `+`, a wrong-arity `new` and any construct outside the vocabulary rather
//!   than approximating it (mechanism: `Result<_, Refusal>`).
//! - `MUST` keep arithmetic domain-aware: unsigned addition and subtraction
//!   saturate, and mixed `U32`/`I32` operands are refused (mechanism:
//!   `Combine`).
//! - `MUST` mark a local or parameter mutable only when the body writes it
//!   (mechanism: `Assigned_` and `Mutated`).
//! - `MUST NOT` emit a fallback arm: every unsupported construct returns a
//!   `Refusal` naming the construct (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not lower destructuring, compound assignment, property assignment,
//!   division, `return` without a value, block-bodied arrow functions or unary
//!   operators other than `!`.
//! - Does not reject `var`: every variable declaration is lowered as a
//!   block-local binding and hoisting is not modelled.
//! - Does not resolve named or generic arrow-parameter annotations; only
//!   primitive annotations are read, and an unannotated parameter is `Any`.
//! - Does not resolve a type graph: types come only from `Scope::Known` and the
//!   selected operation signatures.
//! - Does not guarantee generated Rust compiles; it emits IR only for the
//!   lowered vocabulary.
//!
//! Because: `+` is addition or string concatenation and `-` differs by
//! signedness, so the scope maps every known name to its projected type.
//!
//! Cohesive mechanism: `Refusal`, `Scope`, `Block`, `One` and `Value_` are the
//! lowering vocabulary; the private helpers (`Assigned_`, `Bind`, `Declared`,
//! `Assign`, `For_`, `Update_`, `Conditional`, `Construct`, `Record`,
//! `Coerce`, `Template_`, `Unary_`, `Promote`, `Binary_`, `Integer`, `Call_`,
//! `Method_`, `Intrinsic_`, `Argument_`, `Compare`, `Logic_` and `Combine`)
//! and `Scope`'s private methods serve that vocabulary and splitting them
//! would scatter the refusal rules.

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use oxc_ast::ast;

use super::Project::{
	Arithmetic,
	Comparison,
	Expression,
	Instruction,
	Intrinsic,
	Logic,
	RecordField,
};

/// Why one construct was not lowered.
///
/// A refusal is data, not a panic: the producer records the reason on the
/// member and keeps going, so one unsupported member does not cost the
/// whole projection.
#[derive(Debug, Clone)]
pub struct Refusal {

	/// What could not be expressed, in the reader's terms.
	pub Reason:String,
}

impl Refusal {

	/// Name one refusal.
	pub fn New(Reason:impl Into<String>) -> Self {
		Self { Reason:Reason.into() }
	}
}

impl std::fmt::Display for Refusal {

	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(Formatter, "{}", self.Reason)
	}
}

/// The names one body may refer to, and the type of each.
///
/// The sets grow as `Block` walks its statements, so a local is visible only
/// after the statement that binds it and only inside its own block.
#[derive(Clone)]
pub struct Scope {

	/// The operation's own parameters, by name.
	pub Parameter:BBTreeMap<String, String>,

	/// The operations this projection realised, by name, with their results.
	pub Operation:BBTreeMap<String, String>,

	/// The parameter types each realised operation declares.
	pub Signature:BBTreeMap<String, Vec<String>>,

	/// The names bound earlier in the block being lowered, with their types.
	pub Local:BBTreeMap<String, String>,

	/// Every type this projection carries, by name, with its fields.
	///
	/// A dependency's type is as real as the selected one: `Range` constructs
	/// a `Position`, and the only place that field order is known is here.
	pub Known:BBTreeMap<String, BBTreeMap<String, String>>,

	/// The selected type's name.
	pub Owner:String,

	/// The result type the operation being lowered declared.
	///
	/// A `number` result is `I32`, and a `U32` subtraction that produces it
	/// must be coerced with the same `ToInt32` semantics `| 0` already uses.
	pub Return:String,
}

/// A literal's type is not fixed until its context is known.
const Number:&str = "Number";

impl Scope {

	/// Whether one name may be read here.
	fn Known(&self, Name:&str) -> bool {
		self.Parameter.contains_key(Name) || self.Local.contains_key(Name)
	}

	/// The projected type one name has, if the scope knows it.
	fn Name(&self, Name:&str) -> Option<String> {
		self.Local.get(Name).or_else(|| self.Parameter.get(Name)).cloned()
	}

	/// The projected type one lowered expression has, if it can be known.
	pub(super) fn TypeOf(&self, Expression:&Expression) -> Option<String> {
		match Expression {
			Expression::Length { .. } => Some("U32".to_string()),

			// The result of invoking a callback is the closure's stated result
			// type, which the parameter already carries.
			Expression::Invoke { Callee, .. } => {
				match Callee.as_ref() {
					Expression::Local { Name } => {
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

			Expression::Number { .. } => Some(Number.to_string()),

			Expression::Boolean { .. } => Some("Boolean".to_string()),

			Expression::Null => Some("Null".to_string()),

			Expression::Int32Coerce { .. } => Some("I32".to_string()),

			Expression::This => Some(self.Owner.clone()),

			Expression::Local { Name } => self.Name(Name),

			Expression::Member { Target, Name } => {
				match Target.as_ref() {
					Expression::This => {
						self.Known.get(&self.Owner)?.get(Name).cloned()
					},

					Other => {
						let Target = self.TypeOf(Other)?;

						self.Known.get(&Target)?.get(Name).cloned()
					},
				}
			},

			Expression::Arithmetic { Left, Right, .. } => {
				let Left = self.TypeOf(Left)?;

				let Right = self.TypeOf(Right)?;

				Combine(&Left, &Right).ok().map(|Each| Each.to_string())
			},

			Expression::Call { Method, .. } => {
				self.Operation.get(Method).cloned()
			},

			Expression::Method { Name, .. } => {
				self.Operation.get(Name).cloned()
			},

			Expression::Intrinsic { Argument, .. } => {
				// `Math.max(0, x)` has the type the operands agree on: the
				// literal adopts the other operand's domain, so taking the
				// first argument's type would call a `u32` result a plain
				// number and skip the coercion the declared result needs.
				let Left = self.TypeOf(Argument.first()?)?;

				let Right = self.TypeOf(Argument.get(1)?)?;

				Combine(&Left, &Right).ok().map(|Each| Each.to_string())
			},

			Expression::Construct { Type, .. } => Some(Type.clone()),

			Expression::Text { .. } => Some("String".to_string()),

			Expression::Concat { .. } => Some("String".to_string()),

			Expression::Record { .. } => Some(self.Owner.clone()),

			Expression::Not { .. } | Expression::IsNone { .. } => {
				Some("Boolean".to_string())
			},

			Expression::Some { Value } => {
				let Inner = self.TypeOf(Value)?;

				Some(format!("Option:{Inner}"))
			},

			Expression::Narrowed { Value, Name } => {
				let Inner = self.TypeOf(Value)?;

				let Inner = Inner.strip_prefix("Option:")?.to_string();

				self.Known.get(&Inner)?.get(Name).cloned()
			},

			Expression::Compare { .. } | Expression::Logic { .. } => {
				Some("Boolean".to_string())
			},

			// A closure's projected type is the callback type its consumer
			// expects, `Fn~<parameter>~<result>`. An unstated parameter type is
			// `Any`, matching the scope the body was lowered in, and the body
			// is typed against a scope that knows the parameter.
			Expression::Lambda { Parameter, Type, Body } => {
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

/// Whether two projected types are numeric, and in which domain.
///
/// A literal is `Number` until a context fixes it, so it adopts the other
/// operand's domain. Two different concrete domains are refused: emitting
/// arithmetic between `u32` and `i32` would be a Rust type error inside
/// generated code rather than a refusal a reader can act on.
fn Combine(Left:&str, Right:&str) -> Result<&'static str, Refusal> {

	let Numeric = |Each:&str| matches!(Each, "U32" | "I32" | Number);

	match (Numeric(Left), Numeric(Right)) {
		(true, true) => {},

		_ => {
			return Err(Refusal::New(format!(
				"arithmetic between `{Left}` and `{Right}` is outside the P0 \
				 vocabulary: only numeric operands are lowered"
			)));
		},
	}

	match (Left, Right) {
		(Number, Number) => Ok(Number),

		(Number, "U32") | ("U32", Number) => Ok("U32"),

		(Number, "I32") | ("I32", Number) => Ok("I32"),

		("U32", "U32") => Ok("U32"),

		("I32", "I32") => Ok("I32"),

		_ => {
			Err(Refusal::New(format!(
				"arithmetic between `{Left}` and `{Right}` mixes two numeric \
				 domains"
			)))
		},
	}
}

/// Lower a statement list, in order.
///
/// The scope is copied, not mutated: an inner block inherits the names its
/// parent had reached and returns none of its own.
///
/// # Errors
///
/// Returns a `Refusal` when any statement is outside the vocabulary.
pub fn Block(
	Nodes:&[ast::Statement<'_>],

	Scope:&Scope,
) -> Result<Vec<Instruction>, Refusal> {

	let mut Working = Scope.clone();

	let mut Out = Vec::with_capacity(Nodes.len());

	for Each in Nodes {
		Out.extend(One(Each, &mut Working)?);
	}

	// A binding that a later statement assigns must be mutable in Rust, and
	// this is the only place that sees the whole block at once.
	let mut Assigned:BBTreeSet<String> = BBTreeSet::new();

	Assigned_(&Out, &mut Assigned);

	for Each in &mut Out {
		match Each {
			Instruction::Let { Name, Mutable, .. } => {
				*Mutable = Assigned.contains(Name);
			},

			_ => {},
		}
	}

	Ok(Out)
}

/// Every name assigned anywhere in one block, including inside `if` arms.
fn Assigned_(Nodes:&[Instruction], Into:&mut BBTreeSet<String>) {

	for Each in Nodes {
		match Each {
			Instruction::Assign { Name, .. } => {
				Into.insert(Name.clone());
			},

			Instruction::If { Then, Otherwise, .. } => {
				Assigned_(Then, Into);

				Assigned_(Otherwise, Into);
			},

			Instruction::Push { Target, .. } => {
				match Target {
					Expression::Local { Name } => {
						Into.insert(Name.clone());
					},

					_ => {},
				}
			},

			Instruction::While { Body, .. } => Assigned_(Body, Into),

			_ => {},
		}
	}
}

/// Lower one statement into zero or more instructions.
///
/// # Errors
///
/// Returns a `Refusal` when the statement or one of its expressions is outside
/// the vocabulary.
pub fn One(
	Node:&ast::Statement<'_>,

	Scope:&mut Scope,
) -> Result<Vec<Instruction>, Refusal> {

	match Node {
		ast::Statement::ReturnStatement(Return) => {
			let Value = match &Return.argument {
				Some(Value) => Value_(Value, Scope)?,

				None => {
					return Err(Refusal::New(
						"`return` without a value: the consumer has no \
						 unit-returning operation in P0",
					));
				},
			};

			Ok(vec![Instruction::Return { Value:Coerce(Value, Scope) }])
		},

		ast::Statement::IfStatement(If) => Ok(vec![Conditional(If, Scope)?]),

		ast::Statement::WhileStatement(While) => {
			let Condition = Value_(&While.test, Scope)?;

			let Body = match &While.body {
				ast::Statement::BlockStatement(Inner) => {
					Block(&Inner.body, Scope)?
				},

				Other => {
					let mut Working = Scope.clone();

					One(Other, &mut Working)?
				},
			};

			Ok(vec![Instruction::While { Condition, Body }])
		},

		ast::Statement::ForStatement(For) => For_(For, Scope),

		ast::Statement::BlockStatement(Inner) => Block(&Inner.body, Scope),

		ast::Statement::VariableDeclaration(Declaration) => {
			Bind(&Declaration.declarations, Scope)
		},

		ast::Statement::ExpressionStatement(Expression) => {
			// `target.push(value);` is an instruction, not an assignment: the
			// source discards the returned length and mutates the array.
			match &Expression.expression {
				ast::Expression::CallExpression(Call) => {
					match &Call.callee {
						ast::Expression::StaticMemberExpression(Member) => {
							match Member.property.name.as_str() == "push" {
								true => {
									let Target = Value_(&Member.object, Scope)?;

									let Value = match Call.arguments.first() {
										Some(Each) => {
											Value_(Each.to_expression(), Scope)?
										},

										None => {
											return Err(Refusal::New(
												"`push()` without an argument \
												 is outside the P0 vocabulary"
													.to_string(),
											));
										},
									};

									return Ok(vec![Instruction::Push {
										Target,
										Value,
									}]);
								},

								false => {},
							}
						},

						_ => {},
					}
				},

				_ => {},
			}

			Update_(&Expression.expression, Scope)
		},

		_ => {
			Err(Refusal::New(
				"a statement other than `return`, `if`, a block or a variable \
				 declaration is outside the P0 vocabulary",
			))
		},
	}
}

/// Lower one variable declaration into one binding per declarator.
fn Bind(
	Declarations:&[ast::VariableDeclarator<'_>],

	Scope:&mut Scope,
) -> Result<Vec<Instruction>, Refusal> {

	let mut Out = Vec::with_capacity(Declarations.len());

	for Each in Declarations {
		let Name = match &Each.id {
			ast::BindingPattern::BindingIdentifier(Identifier) => {
				Identifier.name.as_str().to_string()
			},

			_ => {
				return Err(Refusal::New(
					"a destructuring binding is outside the P0 vocabulary",
				));
			},
		};

		let Annotated = Each.type_annotation.as_deref();

		match &Each.init {
			Some(Value) => {
				let Value = Value_(Value, Scope)?;

				let Type = Scope
					.TypeOf(&Value)
					.unwrap_or_else(|| "Unknown".to_string());

				Scope.Local.insert(Name.clone(), Type);

				Out.push(Instruction::Let { Mutable:false, Name, Value });
			},

			// A binding with no initialiser is legal only when the annotation
			// names a primitive this vocabulary can spell and every branch
			// assigns before any read. rustc's definite-assignment analysis is
			// what proves the second half.
			None => {
				let Type = M!(Take_Some_Or(Declared(Annotated), Type, {
					return Err(Refusal::New(format!(
						"`{Name}` is declared without an initialiser and \
						 without a primitive annotation: the vocabulary \
						 cannot name its type"
					)));
				}));

				Scope.Local.insert(Name.clone(), Type.clone());

				Out.push(Instruction::Declare { Name, Type });
			},
		}
	}

	Ok(Out)
}

/// The projected type one declaration annotation names.
///
/// This mirrors the primitive rows of `Extract::TypeName`. It exists because a
/// declaration is lowered here, not there; anything outside the primitives
/// refuses, so the two tables cannot silently disagree about a carried type.
fn Declared(Annotated:Option<&ast::TSTypeAnnotation<'_>>) -> Option<String> {

	match &Annotated?.type_annotation {
		ast::TSType::TSNumberKeyword(_) => Some("U32".to_string()),

		ast::TSType::TSBooleanKeyword(_) => Some("Boolean".to_string()),

		ast::TSType::TSStringKeyword(_) => Some("String".to_string()),

		_ => None,
	}
}

/// Lower one assignment statement.
///
/// Only `=` to a local declared in the same block is accepted. A compound
/// assignment is arithmetic with an implicit read, and a property assignment
/// mutates a value this vocabulary has no mutation rule for.
fn Assign(
	Value:&ast::Expression<'_>,

	Scope:&Scope,
) -> Result<Vec<Instruction>, Refusal> {

	let Assignment = match Value {
		ast::Expression::AssignmentExpression(Assignment) => Assignment,

		_ => {
			return Err(Refusal::New(
				"an expression statement that is not an assignment is outside \
				 the P0 vocabulary",
			));
		},
	};

	match Assignment.operator {
		ast::AssignmentOperator::Assign => {},

		_ => {
			return Err(Refusal::New(
				"a compound assignment is outside the P0 vocabulary: it is an \
				 arithmetic read and a write in one node",
			));
		},
	}

	let Name = match &Assignment.left {
		ast::AssignmentTarget::AssignmentTargetIdentifier(Identifier) => {
			Identifier.name.as_str().to_string()
		},

		_ => {
			return Err(Refusal::New(
				"an assignment target that is not a local name is outside the \
				 P0 vocabulary",
			));
		},
	};

	match Scope.Local.contains_key(&Name) {
		true => {},

		false => {
			return Err(Refusal::New(format!(
				"`{Name}` is assigned without being declared in this block"
			)));
		},
	}

	let Value = Value_(&Assignment.right, Scope)?;

	Ok(vec![Instruction::Assign { Name, Value }])
}

/// Lower one `for` into its initialiser, a loop, and the update.
///
/// TypeScript's `for` and Rust's `while` are the same machine, so the update is
/// appended to the body and the IR keeps one loop node rather than a second one
/// that means the same thing.
fn For_(
	For:&ast::ForStatement<'_>,

	Scope:&Scope,
) -> Result<Vec<Instruction>, Refusal> {

	let mut Working = Scope.clone();

	let mut Out:Vec<Instruction> = Vec::new();

	match &For.init {
		Some(ast::ForStatementInit::VariableDeclaration(Declaration)) => {
			Out.extend(Bind(&Declaration.declarations, &mut Working)?);
		},

		Some(_) => {
			return Err(Refusal::New(
				"a `for` whose initialiser is an expression is outside the P0 \
				 vocabulary",
			));
		},

		None => {},
	}

	let Condition = match &For.test {
		Some(Test) => Value_(Test, &Working)?,

		None => {
			return Err(Refusal::New(
				"a `for` without a condition is outside the P0 vocabulary: \
				 the vocabulary has no unconditional loop",
			));
		},
	};

	let mut Body = match &For.body {
		ast::Statement::BlockStatement(Inner) => Block(&Inner.body, &Working)?,

		Other => {
			let mut Inner = Working.clone();

			One(Other, &mut Inner)?
		},
	};

	match &For.update {
		Some(Update) => {
			Body.extend(Update_(Update, &Working)?);
		},

		None => {},
	}

	Out.push(Instruction::While { Body, Condition });

	Ok(Out)
}

/// Lower one loop update: an increment, a decrement, or an assignment.
fn Update_(
	Value:&ast::Expression<'_>,

	Scope:&Scope,
) -> Result<Vec<Instruction>, Refusal> {

	let Update = match Value {
		ast::Expression::UpdateExpression(Update) => Update,

		_ => return Assign(Value, Scope),
	};

	let Name = match &Update.argument {
		ast::SimpleAssignmentTarget::AssignmentTargetIdentifier(Identifier) => {
			Identifier.name.as_str().to_string()
		},

		_ => {
			return Err(Refusal::New(
				"a loop update on a target that is not a local name is \
				 outside the P0 vocabulary",
			));
		},
	};

	match Scope.Local.contains_key(&Name) {
		true => {},

		false => {
			return Err(Refusal::New(format!(
				"`{Name}` is updated without being declared in this block"
			)));
		},
	}

	let Operator = match Update.operator {
		ast::UpdateOperator::Increment => Arithmetic::SaturatingAdd,

		ast::UpdateOperator::Decrement => Arithmetic::SaturatingSubtract,
	};

	Ok(vec![Instruction::Assign {
		Name:Name.clone(),

		Value:Expression::Arithmetic {
			Operator,

			Left:Box::new(Expression::Local { Name }),

			Right:Box::new(Expression::Number { Value:1 }),
		},
	}])
}

/// Lower one `if`, including both arms.
fn Conditional(
	If:&ast::IfStatement<'_>,

	Scope:&Scope,
) -> Result<Instruction, Refusal> {

	let Condition = Value_(&If.test, Scope)?;

	let Then = match &If.consequent {
		ast::Statement::BlockStatement(Inner) => Block(&Inner.body, Scope)?,

		Other => {
			let mut Working = Scope.clone();

			One(Other, &mut Working)?
		},
	};

	let Otherwise = match &If.alternate {
		Some(ast::Statement::BlockStatement(Inner)) => {
			Block(&Inner.body, Scope)?
		},

		Some(Other) => {
			let mut Working = Scope.clone();

			One(Other, &mut Working)?
		},

		None => Vec::new(),
	};

	Ok(Instruction::If { Condition, Otherwise, Then })
}

/// Lower one expression.
///
/// # Errors
///
/// Returns a `Refusal` when the expression is outside the vocabulary or an
/// operand type cannot be named in this scope.
pub fn Value_(
	Node:&ast::Expression<'_>,

	Scope:&Scope,
) -> Result<Expression, Refusal> {

	match Node {
		ast::Expression::ParenthesizedExpression(Parenthesized) => {
			Value_(&Parenthesized.expression, Scope)
		},

		ast::Expression::StaticMemberExpression(Member) => {
			let Target = Value_(&Member.object, Scope)?;

			let Name = Member.property.name.as_str().to_string();

			// `length` on an array is its element count, which is exactly what
			// the source means. It is safe and exact: no bound, no copy and no
			// panic, so it needs no refusal.
			match (Name.as_str(), Scope.TypeOf(&Target).as_deref()) {
				("length", Some(Type)) if Type.starts_with("Vec<") => {
					return Ok(Expression::Length { Target:Box::new(Target) });
				},

				_ => {},
			}

			// Reading a field of an optional value is a narrowed read: the
			// source has already tested presence in the same `&&` chain, and
			// the consumer's `unwrap` is guarded by that short-circuit.
			match Scope.TypeOf(&Target).as_deref() {
				Some(Type) if Type.starts_with("Option:") => {
					Ok(Expression::Narrowed { Name, Value:Box::new(Target) })
				},

				_ => Ok(Expression::Member { Name, Target:Box::new(Target) }),
			}
		},

		ast::Expression::Identifier(Identifier) => {
			let Name = Identifier.name.as_str();

			// `undefined` is a value, not a name: it is the absent value, and
			// the vocabulary already spells that as `Null`.
			match Name {
				"undefined" => return Ok(Expression::Null),

				_ => {},
			}

			match Scope.Known(Name) {
				true => Ok(Expression::Local { Name:Name.to_string() }),

				false => {
					Err(Refusal::New(format!(
						"`{Name}` is neither a parameter of this operation \
						 nor a local bound earlier in this block"
					)))
				},
			}
		},

		ast::Expression::ThisExpression(_) => Ok(Expression::This),

		ast::Expression::BooleanLiteral(Value) => {
			Ok(Expression::Boolean { Value:Value.value })
		},

		ast::Expression::NullLiteral(_) => Ok(Expression::Null),

		ast::Expression::NumericLiteral(Value) => {
			Ok(Expression::Number { Value:Integer(Value.value)? })
		},

		ast::Expression::StringLiteral(Value) => {
			Ok(Expression::Text {
				Value:M!(Value.value.as_str() |> Map(|Each| Each.to_string()) |> Default),
			})
		},

		ast::Expression::ObjectExpression(Object) => Record(Object, Scope),

		ast::Expression::BinaryExpression(Binary) => Binary_(Binary, Scope),

		ast::Expression::LogicalExpression(Logical) => {
			Ok(Expression::Logic {
				Left:Box::new(Value_(&Logical.left, Scope)?),

				Operator:Logic_(Logical.operator)?,

				Right:Box::new(Value_(&Logical.right, Scope)?),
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
					let Name = match &Each.pattern {
						ast::BindingPattern::BindingIdentifier(Identifier) => {
							Identifier.name.as_str().to_string()
						},

						_ => {
							return Err(Refusal::New(
								"an arrow function whose parameter is not a \
								 plain name is outside the vocabulary"
									.to_string(),
							));
						},
					};

					let Type =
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
						});

					(Name, Type)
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
						)) => Value_(&Expression.expression, &Working)?,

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

			Ok(Expression::Lambda { Body:Box::new(Body), Parameter, Type })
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

/// Lower `new Type(..)` into a field-ordered construction.
fn Construct(
	New:&ast::NewExpression<'_>,

	Scope:&Scope,
) -> Result<Expression, Refusal> {

	let Name = match &New.callee {
		ast::Expression::Identifier(Identifier) => {
			Identifier.name.as_str().to_string()
		},

		_ => {
			return Err(Refusal::New(
				"`new` on an expression that is not a named type is outside \
				 the P0 vocabulary",
			));
		},
	};

	let Field = M!(Take_Some_Or(Scope.Known.get(&Name), Field, {
		return Err(Refusal::New(format!(
			"`new {Name}(..)` constructs a type this projection did not \
			 carry: only the selected type and its declared dependencies can \
			 be constructed"
		)));
	}));

	match New.arguments.len() == Field.len() {
		true => {},

		false => {
			return Err(Refusal::New(format!(
				"`new {Name}(..)` passes {} arguments but the projection \
				 declares {} fields: the field order is the only mapping the \
				 vocabulary can prove",
				New.arguments.len(),

				Field.len()
			)));
		},
	}

	let mut Argument = Vec::with_capacity(New.arguments.len());

	for Each in &New.arguments {
		Argument.push(Value_(Each.to_expression(), Scope)?);
	}

	Ok(Expression::Construct { Argument, Type:Name })
}

/// Lower one object literal into a record.
///
/// Only plain named properties are accepted: a spread or an accessor would
/// make the literal's shape depend on a value this layer cannot see.
fn Record(
	Object:&ast::ObjectExpression<'_>,

	Scope:&Scope,
) -> Result<Expression, Refusal> {

	let mut Field = Vec::with_capacity(Object.properties.len());

	for Each in &Object.properties {
		let Property = match Each {
			ast::ObjectPropertyKind::ObjectProperty(Property) => Property,

			_ => {
				return Err(Refusal::New(
					"a spread or accessor in an object literal is outside the \
					 P0 vocabulary",
				));
			},
		};

		let Name = match &Property.key {
			ast::PropertyKey::StaticIdentifier(Identifier) => {
				Identifier.name.as_str().to_string()
			},

			_ => {
				return Err(Refusal::New(
					"an object literal key that is not a plain name is \
					 outside the P0 vocabulary",
				));
			},
		};

		Field.push(RecordField { Name, Value:Value_(&Property.value, Scope)? });
	}

	Ok(Expression::Record { Field })
}

/// Coerce a value to the operation's declared result domain.
///
/// Promotes a non-optional value to `Some` when the declared result is
/// optional, and wraps a `U32` or `Number` value in `Int32Coerce` when the
/// declared result is `I32`.
fn Coerce(Value:Expression, Scope:&Scope) -> Expression {

	// A value reaching an optional result is promoted exactly as an optional
	// parameter promotes at the call: TypeScript lets `Range` flow into
	// `Range | null`, Rust does not.
	if Scope.Return.starts_with("Option:") {
		match Scope.TypeOf(&Value).as_deref() {
			Some(Type) if Type.starts_with("Option:") => return Value,

			Some("Null") => return Value,

			_ => {
				return Expression::Some { Value:Box::new(Value) };
			},
		}
	}

	match (Scope.Return.as_str(), Scope.TypeOf(&Value).as_deref()) {
		// A literal's domain is not fixed until its context is, so a `Number`
		// reaching an `I32` result is coerced exactly as a `U32` is.
		("I32", Some("U32")) | ("I32", Some("Number")) => {
			Expression::Int32Coerce { Value:Box::new(Value) }
		},

		_ => Value,
	}
}

/// Lower one template literal into a chain of concatenations.
///
/// A template is text and values interleaved. The consumer already lowers
/// `Concat` to one formatting call, so the chain is the faithful shape and
/// needs no separate instruction.
fn Template_(
	Template:&ast::TemplateLiteral<'_>,

	Scope:&Scope,
) -> Result<Expression, Refusal> {

	let mut Part:Vec<Expression> = Vec::new();

	for (Index, Each) in Template.quasis.iter().enumerate() {
		let Text = Each
			.value
			.cooked
			.as_ref()
			.map(|Each| M!(Each.as_str() |> Map(|s| s.to_string()) |> Default))
			.unwrap_or_else(|| Each.value.raw.as_str().to_string());

		Part.push(Expression::Text { Value:Text });

		match Template.expressions.get(Index) {
			Some(Value) => {
				Part.push(Value_(Value, Scope)?);
			},

			None => {},
		}
	}

	let mut Into = Part.into_iter();

	let mut Out = M!(Take_Some_Or(
		Into.next(),

		First,

		Expression::Text { Value:String::new() }
	));

	for Each in Into {
		Out = Expression::Concat { Left:Box::new(Out), Right:Box::new(Each) };
	}

	Ok(Out)
}

/// Lower one unary expression.
///
/// `!` is two different operations in TypeScript, and the operand's projected
/// type decides which: a boolean is negated, an optional is tested for absence.
/// Guessing either would compile and then disagree with the reference.
fn Unary_(
	Unary:&ast::UnaryExpression<'_>,

	Scope:&Scope,
) -> Result<Expression, Refusal> {

	match Unary.operator {
		ast::UnaryOperator::LogicalNot => {
			let Value = Value_(&Unary.argument, Scope)?;

			match Scope.TypeOf(&Value).as_deref() {
				Some(Type) if Type.starts_with("Option:") => {
					Ok(Expression::IsNone { Value:Box::new(Value) })
				},

				Some("Boolean") => {
					Ok(Expression::Not { Value:Box::new(Value) })
				},

				_ => {
					Err(Refusal::New(
						"`!` on a value that is neither a boolean nor an \
						 optional is outside the P0 vocabulary",
					))
				},
			}
		},

		_ => {
			Err(Refusal::New(
				"a unary operator other than `!` is outside the P0 vocabulary",
			))
		},
	}
}

/// Promote an argument to `Some(..)` when the callee expects an optional.
///
/// TypeScript lets a non-null value reach an `IPosition | null` parameter
/// directly. Rust does not, so the call site is where the promotion belongs -
/// and it is the call site that knows which parameter it is filling.
fn Promote(
	Argument:Vec<Expression>,

	Expected:Option<&Vec<String>>,

	Scope:&Scope,
) -> Vec<Expression> {

	let Expected = M!(Take_Some_Or(Expected, Expected, return Argument));

	Argument
		.into_iter()
		.enumerate()
		.map(|(Index, Each)| {
			let Wanted =
				M!(Take_Some_Or(Expected.get(Index), Wanted, return Each));

			match Wanted.starts_with("Option:") {
				true => {
					match Scope.TypeOf(&Each).as_deref() {
						Some(Type) if Type.starts_with("Option:") => Each,

						_ => Expression::Some { Value:Box::new(Each) },
					}
				},

				false => Each,
			}
		})
		.collect()
}

/// Lower one binary expression.
///
/// `a | 0` is JavaScript's integer coercion and is the only bitwise form the
/// vocabulary accepts; any other bitwise operand is refused by name rather
/// than approximated.
fn Binary_(
	Binary:&ast::BinaryExpression<'_>,

	Scope:&Scope,
) -> Result<Expression, Refusal> {

	match Binary.operator {
		ast::BinaryOperator::BitwiseOR => {
			let Zero = match &Binary.right {
				ast::Expression::NumericLiteral(Value) => Value.value == 0.0,

				_ => false,
			};

			match Zero {
				true => {
					Ok(Expression::Int32Coerce {
						Value:Box::new(Value_(&Binary.left, Scope)?),
					})
				},

				false => {
					Err(Refusal::New(
						"a bitwise `|` other than `| 0` is outside the P0 \
						 vocabulary: only the integer coercion is modelled",
					))
				},
			}
		},

		ast::BinaryOperator::Addition
		| ast::BinaryOperator::Subtraction
		| ast::BinaryOperator::Multiplication => {
			let Left = Value_(&Binary.left, Scope)?;

			let Right = Value_(&Binary.right, Scope)?;

			let LeftType = Scope.TypeOf(&Left).ok_or_else(|| {
				Refusal::New(
					"the left operand's type is not known here, so its \
					 arithmetic cannot be lowered",
				)
			})?;

			let RightType = Scope.TypeOf(&Right).ok_or_else(|| {
				Refusal::New(
					"the right operand's type is not known here, so its \
					 arithmetic cannot be lowered",
				)
			})?;

			// `+` is concatenation whenever an operand is text, and the check
			// has to happen before the numeric combination: `Combine` refuses
			// a string operand by design.
			if Binary.operator == ast::BinaryOperator::Addition
				&& (LeftType == "String" || RightType == "String")

			{
				return Ok(Expression::Concat {
					Left:Box::new(Left),

					Right:Box::new(Right),
				});
			}

			let Domain = Combine(&LeftType, &RightType)?;

			let Operator = match (Binary.operator, Domain) {
				(ast::BinaryOperator::Addition, "U32") => {
					Arithmetic::SaturatingAdd
				},

				(ast::BinaryOperator::Addition, _) => Arithmetic::Add,

				(ast::BinaryOperator::Subtraction, "U32") => {
					Arithmetic::SaturatingSubtract
				},

				(ast::BinaryOperator::Subtraction, _) => Arithmetic::Subtract,

				(..) => Arithmetic::Multiply,
			};

			Ok(Expression::Arithmetic {
				Left:Box::new(Left),

				Operator,

				Right:Box::new(Right),
			})
		},

		ast::BinaryOperator::Division => {
			Err(Refusal::New(
				"`/` is floating-point division in JavaScript; an integer \
				 lowering would silently disagree",
			))
		},

		Other => {
			Ok(Expression::Compare {
				Left:Box::new(Value_(&Binary.left, Scope)?),

				Operator:Compare(Other)?,

				Right:Box::new(Value_(&Binary.right, Scope)?),
			})
		},
	}
}

/// One integer literal, exactly as written.
fn Integer(Value:f64) -> Result<i64, Refusal> {

	let Exact = Value.is_finite()

		&& Value.fract() == 0.0
		&& Value >= (i64::MIN as f64)

		&& Value <= (i64::MAX as f64);

	match Exact {
		true => Ok(Value as i64),

		false => {
			Err(Refusal::New(format!(
				"the numeric literal `{Value}` is not an integer in the i64 \
				 domain"
			)))
		},
	}
}

/// Lower one call: a callback invocation, an intrinsic, a static operation,
/// or a method on `this`.
fn Call_(
	Call:&ast::CallExpression<'_>,

	Scope:&Scope,
) -> Result<Expression, Refusal> {

	let Member = match &Call.callee {
		// A parameter holding a callback is invoked, not called: `getLength(f)`
		// names a value, where `Type.operation(..)` names an operation and
		// `this.operation(..)` names the receiver's.
		ast::Expression::Identifier(Identifier)

			if Scope.Parameter.contains_key(Identifier.name.as_str()) =>
		{
			let Callee = Value_(&Call.callee, Scope)?;

			let Argument = Argument_(Call, Scope)?;

			return Ok(Expression::Invoke {
				Argument,

				Callee:Box::new(Callee),
			});
		},

		ast::Expression::StaticMemberExpression(Member) => Member,

		_ => {
			return Err(Refusal::New(
				"a call that is neither `Type.operation(..)`, `Math.max(..)` \
				 nor `this.operation(..)` is outside the P0 vocabulary",
			));
		},
	};

	let Property = Member.property.name.as_str().to_string();

	match &Member.object {
		ast::Expression::Identifier(Identifier) => {
			let Target = Identifier.name.as_str().to_string();

			match Target.as_str() {
				"Math" => Intrinsic_(Call, &Property, Scope),

				_ => {
					let Argument = Argument_(Call, Scope)?;

					let Argument = Promote(
						Argument,

						Scope.Signature.get(&Property),

						Scope,
					);

					match Scope.Operation.contains_key(&Property) {
						true => {
							Ok(Expression::Call {
								Argument,
								Method:Property,
								Target,
							})
						},

						false => {
							Err(Refusal::New(format!(
								"`{Target}.{Property}` is not an operation \
								 this projection realised"
							)))
						},
					}
				},
			}
		},

		ast::Expression::ThisExpression(_) => {
			let Argument = Argument_(Call, Scope)?;

			Method_(&Property, Argument, Scope)
		},

		_ => {
			Err(Refusal::New(
				"a call on a value other than `this` or a named type is \
				 outside the P0 vocabulary",
			))
		},
	}
}

/// Lower `this.name(..)`.
fn Method_(
	Name:&str,

	Argument:Vec<Expression>,

	Scope:&Scope,
) -> Result<Expression, Refusal> {

	let Argument = Promote(Argument, Scope.Signature.get(Name), Scope);

	match Scope.Operation.contains_key(Name) {
		true => {},

		false => {
			return Err(Refusal::New(format!(
				"`this.{Name}(..)` is not an operation this projection \
				 realised"
			)));
		},
	}

	match Scope.Signature.get(Name) {
		Some(Expected) if Expected.len() == Argument.len() => {},

		Some(Expected) => {
			return Err(Refusal::New(format!(
				"`this.{Name}(..)` passes {} arguments but the projection \
				 declares {}: a partial default call is not representable",
				Argument.len(),

				Expected.len()
			)));
		},

		None => {
			return Err(Refusal::New(format!(
				"`this.{Name}(..)` has no declared arity in this projection"
			)));
		},
	}

	Ok(Expression::Method { Argument, Name:Name.to_string() })
}

/// Lower one qualified intrinsic: `Math.max` or `Math.min`.
fn Intrinsic_(
	Call:&ast::CallExpression<'_>,

	Method:&str,

	Scope:&Scope,
) -> Result<Expression, Refusal> {

	let Intrinsic = match Method {
		"max" => Intrinsic::Max,

		"min" => Intrinsic::Min,

		Other => {
			return Err(Refusal::New(format!(
				"`Math.{Other}(..)` is outside the P0 vocabulary: only \
				 `Math.max` is modelled"
			)));
		},
	};

	let Argument = Argument_(Call, Scope)?;

	match Argument.len() == 2 {
		true => Ok(Expression::Intrinsic { Argument, Intrinsic }),

		false => {
			Err(Refusal::New(format!(
				"`Math.max(..)` takes two arguments in this vocabulary, not {}",

				Argument.len()
			)))
		},
	}
}

/// Lower every call argument.
fn Argument_(
	Call:&ast::CallExpression<'_>,

	Scope:&Scope,
) -> Result<Vec<Expression>, Refusal> {

	let mut Argument = Vec::with_capacity(Call.arguments.len());

	for Each in &Call.arguments {
		Argument.push(Value_(Each.to_expression(), Scope)?);
	}

	Ok(Argument)
}

/// The comparison one binary operator names.
fn Compare(Operator:ast::BinaryOperator) -> Result<Comparison, Refusal> {

	match Operator {
		ast::BinaryOperator::LessThan => Ok(Comparison::LessThan),

		ast::BinaryOperator::LessEqualThan => Ok(Comparison::LessThanOrEqual),

		ast::BinaryOperator::GreaterThan => Ok(Comparison::GreaterThan),

		ast::BinaryOperator::GreaterEqualThan => {
			Ok(Comparison::GreaterThanOrEqual)
		},

		ast::BinaryOperator::StrictEquality => Ok(Comparison::StrictEqual),

		ast::BinaryOperator::StrictInequality => Ok(Comparison::StrictNotEqual),

		ast::BinaryOperator::Equality => Ok(Comparison::Equal),

		ast::BinaryOperator::Inequality => Ok(Comparison::NotEqual),

		_ => {
			Err(Refusal::New(
				"a binary operator other than a comparison is outside the P0 \
				 vocabulary",
			))
		},
	}
}

/// The connective one logical operator names.
fn Logic_(Operator:ast::LogicalOperator) -> Result<Logic, Refusal> {

	match Operator {
		ast::LogicalOperator::And => Ok(Logic::And),

		ast::LogicalOperator::Or => Ok(Logic::Or),

		_ => {
			Err(Refusal::New(
				"a logical operator other than `&&` or `||` is outside the P0 \
				 vocabulary",
			))
		},
	}
}
