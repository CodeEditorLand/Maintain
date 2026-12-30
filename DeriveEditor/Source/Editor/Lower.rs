//! # DeriveEditor::Editor::Lower: one TypeScript construct into IR, or a refusal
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

#[path = "Lower/Binding.rs"]
pub mod Binding;

#[path = "Lower/Contract.rs"]
pub mod Contract;

#[path = "Lower/Expression.rs"]
pub mod Expression;

#[path = "Lower/Operator.rs"]
pub mod Operator;

#[path = "Lower/Statement.rs"]
pub mod Statement;
