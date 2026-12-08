//! # Derive::Editor::Lower: one TypeScript construct into IR, or a refusal
//!
//! ## What this is
//!
//! The lowering vocabulary and nothing else: `return`, `if`/`else`, a block,
//! `const`/`let` bindings, member access, parameter and local reads, `this`,
//! booleans, integers, the eight comparisons, `&&`, `||`, subtraction,
//! multiplication, JavaScript's `| 0` integer coercion, and a call to a
//! realised operation of this projection. Every other node is refused with
//! the reason a reader needs.
//!
//! ## Why it exists
//!
//! A lowerer that guesses is worse than one that fails, because a guessed
//! translation compiles and then disagrees with the reference silently.
//! Keeping the vocabulary closed and the refusal explicit is what makes
//! the parity harness meaningful: a red test means the lowering is wrong,
//! never that a node was invented.
//!
//! ## What it refuses
//!
//! - An unknown identifier: a name that is neither a parameter of the member
//!   being lowered nor a local bound earlier in its own block is refused,
//!   rather than becoming a free variable the consumer would have to resolve.
//! - An unknown callee: a call is lowered only when its target is an operation
//!   this projection actually realised.
//! - `+`: in TypeScript it is both addition and string concatenation, and this
//!   layer cannot tell them apart. Emitting an arithmetic node for a string
//!   join would turn a refusal into a Rust type error inside generated code.
//! - `/`: JavaScript division is floating point; an integer lowering would
//!   silently disagree with the reference.
//! - `var`: it hoists, and the vocabulary has no hoisting rule.
//! - Any node outside the table above, with its construct named.
//!
//! Implementation detail: `Block`, `One`, `Bind`, `Value_`, `Binary_`,
//! `Compare`, `Logic_` and `Call` are the whole vocabulary; there is no
//! fallback arm that emits something approximate.

use std::collections::BTreeSet;

use oxc_ast::ast;

use super::Project::{Arithmetic, Comparison, Expression, Instruction, Logic};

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

/// The names one body may refer to.
///
/// The set grows as `Block` walks its statements, so a local is visible only
/// after the statement that binds it and only inside its own block.
#[derive(Clone)]
pub struct Scope {
	/// The operation's own parameter names.
	pub Parameter:BTreeSet<String>,

	/// The operations this projection realised, by name.
	pub Operation:BTreeSet<String>,

	/// The names bound earlier in the block being lowered.
	pub Local:BTreeSet<String>,
}

impl Scope {
	/// Whether one name may be read here.
	fn Known(&self, Name:&str) -> bool {
		self.Parameter.contains(Name) || self.Local.contains(Name)
	}
}

/// Lower a statement list, in order.
///
/// The scope is copied, not mutated: an inner block inherits the names its
/// parent had reached and returns none of its own.
pub fn Block(
	Nodes:&[ast::Statement<'_>],

	Scope:&Scope,
) -> Result<Vec<Instruction>, Refusal> {
	let mut Working = Scope.clone();

	let mut Out = Vec::with_capacity(Nodes.len());

	for Each in Nodes {
		Out.extend(One(Each, &mut Working)?);
	}

	Ok(Out)
}

/// Lower one statement into zero or more instructions.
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

			Ok(vec![Instruction::Return { Value }])
		},

		ast::Statement::IfStatement(If) => Ok(vec![Conditional(If, Scope)?]),

		ast::Statement::BlockStatement(Inner) => Block(&Inner.body, Scope),

		ast::Statement::VariableDeclaration(Declaration) => {
			Bind(&Declaration.declarations, Scope)
		},

		_ => {
			Err(Refusal::New(
				"a statement other than `return`, `if`, a block or a variable \
				 declaration is outside the P0 vocabulary",
			))
		},
	}
}

/// Lower one `const` or `let` declaration into one binding per declarator.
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

		let Value = match &Each.init {
			Some(Value) => Value_(Value, Scope)?,

			None => {
				return Err(Refusal::New(format!(
					"`{Name}` is declared without an initialiser: the \
					 vocabulary has no deferred assignment"
				)));
			},
		};

		Scope.Local.insert(Name.clone());

		Out.push(Instruction::Let { Name, Value });
	}

	Ok(Out)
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

	Ok(Instruction::If { Condition, Then, Otherwise })
}

/// Lower one expression.
pub fn Value_(
	Node:&ast::Expression<'_>,

	Scope:&Scope,
) -> Result<Expression, Refusal> {
	match Node {
		ast::Expression::ParenthesizedExpression(Parenthesized) => {
			Value_(&Parenthesized.expression, Scope)
		},

		ast::Expression::StaticMemberExpression(Member) => {
			Ok(Expression::Member {
				Target:Box::new(Value_(&Member.object, Scope)?),

				Name:Member.property.name.as_str().to_string(),
			})
		},

		ast::Expression::Identifier(Identifier) => {
			let Name = Identifier.name.as_str();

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

		ast::Expression::NumericLiteral(Value) => {
			Ok(Expression::Number { Value:Integer(Value.value)? })
		},

		ast::Expression::BinaryExpression(Binary) => Binary_(Binary, Scope),

		ast::Expression::LogicalExpression(Logical) => {
			Ok(Expression::Logic {
				Operator:Logic_(Logical.operator)?,

				Left:Box::new(Value_(&Logical.left, Scope)?),

				Right:Box::new(Value_(&Logical.right, Scope)?),
			})
		},

		ast::Expression::CallExpression(Call) => Call_(Call, Scope),

		_ => {
			Err(Refusal::New(
				"an expression other than a member, a name, `this`, a \
				 boolean, an integer, a comparison, a connective, an \
				 arithmetic operation, `| 0` or a realised call is outside \
				 the P0 vocabulary",
			))
		},
	}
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

		ast::BinaryOperator::Subtraction => {
			Ok(Expression::Arithmetic {
				Operator:Arithmetic::Subtract,

				Left:Box::new(Value_(&Binary.left, Scope)?),

				Right:Box::new(Value_(&Binary.right, Scope)?),
			})
		},

		ast::BinaryOperator::Multiplication => {
			Ok(Expression::Arithmetic {
				Operator:Arithmetic::Multiply,

				Left:Box::new(Value_(&Binary.left, Scope)?),

				Right:Box::new(Value_(&Binary.right, Scope)?),
			})
		},

		ast::BinaryOperator::Addition => {
			Err(Refusal::New(
				"`+` is addition or string concatenation, and the vocabulary \
				 cannot tell them apart; it is refused rather than guessed",
			))
		},

		ast::BinaryOperator::Division => {
			Err(Refusal::New(
				"`/` is floating-point division in JavaScript; an integer \
				 lowering would silently disagree",
			))
		},

		Other => {
			Ok(Expression::Compare {
				Operator:Compare(Other)?,

				Left:Box::new(Value_(&Binary.left, Scope)?),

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

/// Lower one call to a realised operation of this projection.
fn Call_(
	Call:&ast::CallExpression<'_>,

	Scope:&Scope,
) -> Result<Expression, Refusal> {
	let (Target, Method) = match &Call.callee {
		ast::Expression::StaticMemberExpression(Member) => {
			let Target = match &Member.object {
				ast::Expression::Identifier(Identifier) => {
					Identifier.name.as_str().to_string()
				},

				_ => {
					return Err(Refusal::New(
						"a call target that is not a named type is outside \
						 the P0 vocabulary",
					));
				},
			};

			(Target, Member.property.name.as_str().to_string())
		},

		_ => {
			return Err(Refusal::New(
				"a call that is not `Type.operation(...)` is outside the P0 \
				 vocabulary",
			));
		},
	};

	match Scope.Operation.contains(&Method) {
		true => {},

		false => {
			return Err(Refusal::New(format!(
				"`{Target}.{Method}` is not an operation this projection \
				 realised"
			)));
		},
	}

	let mut Argument = Vec::with_capacity(Call.arguments.len());

	for Each in &Call.arguments {
		Argument.push(match Each {
			ast::Argument::ThisExpression(_) => Expression::This,

			ast::Argument::Identifier(Identifier) => {
				let Name = Identifier.name.as_str();

				match Scope.Known(Name) {
					true => Expression::Local { Name:Name.to_string() },

					false => {
						return Err(Refusal::New(format!(
							"`{Name}` is neither a parameter of this \
							 operation nor a local bound earlier in this block"
						)));
					},
				}
			},

			_ => {
				return Err(Refusal::New(
					"a call argument other than `this` or a name is outside \
					 the P0 vocabulary",
				));
			},
		});
	}

	Ok(Expression::Call { Target, Method, Argument })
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
