//! # Derive::Editor::Project: the behavioural IR a consumer reads
//!
//! ## Contract
//!
//! - `Schema`: the wire schema string `"Land.BehaviouralIR/0"` these records
//!   are written against.
//! - `Projection` and its nested records form one owned, serializable
//!   representation of a selected source module: source identity, selected
//!   types, fields, operations, lowered bodies or `Unsupported` reasons, and
//!   diagnostics.
//! - `MUST` own every field: no `&str` borrowed from the source text or OXC
//!   arena appears here (mechanism: `String`/`Vec` fields).
//! - `MUST NOT` omit a member silently: a refused member keeps its place with
//!   `Unsupported` set (mechanism: `Operation::Unsupported`).
//! - `MUST` record a TypeScript `number` decision and any interface collapse in
//!   `Diagnostic::Note` (mechanism: `Extract`'s notes).
//!
//! ## Limits
//!
//! - Does not provide the consumer's reading types: consumers declare their own
//!   and rely on the wire format's bytes.
//! - Does not resolve types: fields and parameters carry the names `Extract`
//!   declared.
//! - Does not include a separate kind discriminator between a class and an
//!   enum: `Field` versus `Variant` is the discriminator.
//!
//! Because: the consumer's build-time closure must stay free of this
//! OXC-dependent crate, so the wire format's contract is its bytes.
//!
//! Cohesive mechanism: `Projection` and its nested records (`SourceIdentity`,
//! `Module`, `Type`, `Field`, `Parameter`, `Operation`, `Instruction`,
//! `Expression` and the enums) form one serialized schema; splitting them
//! would scatter the wire shape.

use serde::{Deserialize, Serialize};

/// The schema version this module declares.
pub const Schema:&str = "Land.BehaviouralIR/0";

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

	/// What produced this projection.
	///
	/// Without this the plan records what it was derived from but not what
	/// derived it, so a change to a lowering rule invalidates every downstream
	/// artifact with nothing in the plan to explain why. `Deterministic-
	/// Computation` rule 4 requires the implementation to be identified
	/// separately from its input; this is that identity.
	#[serde(default)]
	pub Generator:GeneratorIdentity,
}

/// The identity of the program that wrote a projection.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct GeneratorIdentity {

	/// The producer's crate name.
	pub Name:String,

	/// The producer's crate version.
	pub Version:String,

	/// The producer's build identity: a digest over its own declared inputs.
	///
	/// `unrecorded` is a value, not an absence: a plan that could not name its
	/// generator must not be treated as reusable evidence.
	pub Build:String,
}

impl Default for GeneratorIdentity {

	/// A plan that predates this field names no generator, and says so.
	fn default() -> Self {
		Self {
			Build:"unrecorded".to_string(),

			Name:"unrecorded".to_string(),

			Version:"unrecorded".to_string(),
		}
	}
}

impl GeneratorIdentity {

	/// The identity of the running producer.
	pub fn Current() -> Self {
		Self {
			Build:option_env!("LAND_BUILD_IDENTITY")
				.unwrap_or("unrecorded")
				.to_string(),

			Name:env!("CARGO_PKG_NAME").to_string(),

			Version:env!("CARGO_PKG_VERSION").to_string(),
		}
	}
}

/// One byte range in the source that was parsed.
///
/// A projection that names a member without saying where it is cannot be
/// audited: the reader has a fact and no way back to the text that produced
/// it. `VSCode-Derivation` requires every fact to carry its warrant, and the
/// span is the part of that warrant the producer can always supply.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {

	/// The first byte of the construct.
	pub Start:u32,

	/// One past its last byte.
	pub End:u32,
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

	/// The other modules this projection also carries.
	///
	/// A selected type may name a type from another module - `Range` names
	/// `Position` - and a consumer cannot emit a struct whose field type it
	/// has never seen. Each dependency is recorded with its own path,
	/// revision and fingerprint, so the projection's provenance is the set
	/// of bytes it was built from, not just the primary file.
	#[serde(default)]
	pub Dependency:Vec<SourceIdentity>,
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

	/// Where the declaration sits in its source.
	pub Span:Span,

	/// The upstream superclass, when the class declares one.
	///
	/// A subclass's state is flattened into `Field` and inherited instance
	/// operations are emitted as `Delegate` forwarders; this field records
	/// the base name.
	#[serde(default)]
	pub Extends:Option<String>,

	/// The owned fields, in source order.
	pub Field:Vec<Field>,

	/// Every member of the upstream class, lowered or refused.
	pub Operation:Vec<Operation>,

	/// Four digests over this projection, so a consumer can tell which kind
	/// of change invalidated it.
	#[serde(default)]
	pub Fingerprint:Fingerprint,

	/// The variants, when the declaration is an enum rather than a class.
	///
	/// A type with variants has no fields, and a type with fields has no
	/// variants: the two lists are the discriminator, so there is no separate
	/// kind to keep in step with the declaration it came from.
	#[serde(default)]
	pub Variant:Vec<Variant>,

	/// The service, when the declaration is a `createDecorator` binding rather
	/// than a type.
	///
	/// A service is an identity, not a shape:
	/// `createDecorator<ICommandService>` names the contract, and the string
	/// is the key the dependency graph looks up. Emitting it as a struct would
	/// lose the identity; emitting it as nothing would lose the contract.
	#[serde(default)]
	pub Service:Option<Service>,
}

/// One service identity.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Service {

	/// The exported name, e.g. `ICommandService`.
	pub Name:String,

	/// The identity string, e.g. `commandService`.
	///
	/// This is the value that crosses the dependency graph, so it is kept
	/// exactly as written.
	pub Identity:String,

	/// The contract the decorator was parameterised with, e.g.
	/// `ICommandService`.
	pub Contract:String,
}

/// Four digests over one projection, so invalidation can be scoped.
///
/// A comment change must not invalidate a generated executable; a comparison
/// change must. One digest cannot tell those apart, so there are four. They
/// are deliberately not a Salsa revision: this is the durable fact a later
/// Salsa session would compare against, not the session itself.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Fingerprint {

	/// The source text, byte for byte.
	pub Source:u64,

	/// The lowered behaviour, with spans and notes excluded, so moving a
	/// member or reflowing a comment does not read as a behavioural change.
	pub Behaviour:u64,

	/// The declared surface: type names, field types, parameter and result
	/// types, and variant values. No bodies.
	pub Contract:u64,

	/// The comment text, in source order.
	///
	/// Separate from `Source` so a documentation-only change can be told from
	/// a whitespace change: both move `Source`, only one moves this.
	pub Documentation:u64,
}

/// One enum variant.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Variant {

	/// The variant name.
	pub Name:String,

	/// The discriminant the source states, in the source's own numbering.
	///
	/// Kept as written rather than renumbered from zero: `MarkerSeverity`
	/// declares 1, 2, 4 and 8, and those numbers cross a wire. Compacting them
	/// would change what every existing message means.
	///
	/// A string enum has no discriminant, so this is zero and `Text` carries
	/// the value the source states instead.
	#[serde(default)]
	pub Value:i64,

	/// The text, when the source states a string value.
	#[serde(default)]
	pub Text:Option<String>,
}

/// One owned field.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Field {

	/// The field name, in upstream spelling.
	pub Name:String,

	/// The projected type, resolved by `Extract`, never guessed by the
	/// consumer.
	pub Type:String,

	/// Whether the field comes from a superclass.
	///
	/// A subclass's state is flattened into one struct, base fields first,
	/// because that is the order `super(..)` assigns them. The flag is what
	/// lets a reader tell inherited state from declared state without
	/// consulting the base.
	#[serde(default)]
	pub Inherited:bool,
}

/// One operation parameter.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Parameter {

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

/// One lowered step of an operation body.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "Kind")]
pub enum Instruction {

	/// Return one expression.
	Return {
		/// The returned expression.
		Value:Expression,
	},

	/// Bind one expression to a local name.
	///
	/// A local exists only for the statements that follow it in its own
	/// block: `Lower::Block` grows its scope per statement, and an inner
	/// block receives a copy, so a name declared inside an `if` arm never
	/// escapes it.
	Let {
		/// The bound name, in upstream spelling.
		Name:String,

		/// The bound value.
		Value:Expression,

		/// Whether a later statement in this block assigns to the name.
		///
		/// Rust requires the binding to be mutable for that, and the producer
		/// knows it because it has already lowered the whole block.
		#[serde(default)]
		Mutable:bool,
	},

	/// Declare one local without a value: `let x: number;`.
	///
	/// TypeScript allows a binding whose every branch assigns before any read.
	/// Rust allows the same shape - `let mut x: u32;` - and rustc's definite
	/// assignment analysis is what proves the source's guarantee.
	Declare {
		/// The declared name, in upstream spelling.
		Name:String,

		/// The projected type from the annotation.
		Type:String,
	},

	/// Assign to a local that was declared earlier: `x = value;`.
	Assign {
		/// The assigned name, in upstream spelling.
		Name:String,

		/// The assigned value.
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

	/// Append one value to an array: `target.push(value)`.
	///
	/// An instruction, not an expression: TypeScript's `push` returns the new
	/// length, and every call site in the selected modules discards it.
	/// Emitting it as a statement keeps the receiver mutable and the result
	/// unused, which is what the source does.
	Push {
		/// The array being appended to.
		Target:Expression,

		/// The value appended.
		Value:Expression,
	},

	/// Repeat while one expression holds.
	///
	/// A `for` is desugared into its initialiser, this loop, and the update
	/// appended to the body: TypeScript's `for` and Rust's `while` are the same
	/// machine, and the desugaring keeps the IR to one loop node.
	While {
		/// The condition, re-evaluated before each iteration.
		Condition:Expression,

		/// The steps of one iteration.
		Body:Vec<Instruction>,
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

	/// Read a parameter or a local bound earlier in the block.
	Local {
		/// The name, in upstream spelling.
		Name:String,
	},

	/// The receiver of an instance operation.
	This,

	/// A boolean constant.
	Boolean {
		/// The constant's value.
		Value:bool,
	},

	/// A numeric constant.
	Number {
		/// The constant's value, exactly as the source wrote it.
		Value:i64,
	},

	/// The absent value: `null` or `undefined`.
	Null,

	/// A string constant.
	Text {
		/// The constant's value, exactly as the source wrote it.
		Value:String,
	},

	/// Join two values as text.
	///
	/// JavaScript's `+` is this whenever an operand is a string, and the
	/// consumer lowers it to one formatting call so a number and a string
	/// join without the projection inventing a conversion per operand.
	Concat {
		/// The left operand.
		Left:Box<Expression>,

		/// The right operand.
		Right:Box<Expression>,
	},

	/// Build a record from named fields.
	Record {
		/// The fields, in source order.
		Field:Vec<RecordField>,
	},

	/// Arithmetic on two numbers: `+`, `-` or `*` in the signed or unsigned
	/// domain.
	///
	/// String `+` becomes `Concat` instead. `/` is not here: JavaScript
	/// division is floating point and an integer lowering would silently
	/// disagree.
	Arithmetic {
		/// Which operation.
		Operator:Arithmetic,

		/// The left operand.
		Left:Box<Expression>,

		/// The right operand.
		Right:Box<Expression>,
	},

	/// Coerce a number to a signed 32-bit integer: `value | 0`.
	///
	/// For a value in the `U32` or `Number` domain this is exactly
	/// JavaScript's `ToInt32`, which is why the consumer can lower it to
	/// `as i32` rather than reimplementing the coercion.
	Int32Coerce {
		/// The coerced value.
		Value:Box<Expression>,
	},

	/// `!value` over a boolean.
	Not {
		/// The negated value.
		Value:Box<Expression>,
	},

	/// `!value` over a value that may be absent: `value.is_none()`.
	///
	/// TypeScript's `!` is truthiness, and on a nullable value that is exactly
	/// "is it absent". A separate node keeps the two meanings from being
	/// confused in the consumer.
	IsNone {
		/// The tested value.
		Value:Box<Expression>,
	},

	/// `Some(value)`, when a non-optional value reaches an optional parameter.
	Some {
		/// The wrapped value.
		Value:Box<Expression>,
	},

	/// Read a field through a presence check: `value.as_ref().unwrap().name`.
	///
	/// The unwrap is guarded by the source's own short-circuit: every such read
	/// in the vocabulary follows an `is_none()` test on the same value in the
	/// same `&&` chain.
	Narrowed {
		/// The optional value being narrowed.
		Value:Box<Expression>,

		/// The field read after the check.
		Name:String,
	},

	/// The element count of an array: `target.length`.
	///
	/// Its own variant rather than a `Member`, because it is not a field: the
	/// consumer must reach the count through the container's own operation, and
	/// the projected type says so.
	Length {
		/// The array whose count is read.
		Target:Box<Expression>,
	},

	/// Invoke a value: `callee(argument, ..)`.
	///
	/// Distinct from `Call`, which names a type's operation, and from `Method`,
	/// which names the receiver's. A local holding a callback is neither, and
	/// spelling it as either would produce a call to something that does not
	/// exist.
	Invoke {
		/// The value being called.
		Callee:Box<Expression>,

		/// The arguments, in source order.
		Argument:Vec<Expression>,
	},

	/// A closure value: `(v) => body`.
	///
	/// The consumer spells it `Box::new(move |v| body)`, matching the
	/// `Box<dyn Fn>` representation a callback parameter already has. A lambda
	/// is a value, so it must be storable and returnable - which is why it is
	/// boxed rather than left as a bare closure.
	Lambda {
		/// The parameter name, in upstream spelling.
		Parameter:String,

		/// The parameter's projected type, when the source states one.
		Type:Option<String>,

		/// The body, lowered with the parameter in scope.
		Body:Box<Expression>,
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

	/// Invoke a realised instance operation on the receiver: `this.name(..)`.
	Method {
		/// The operation name, in upstream spelling.
		Name:String,

		/// The arguments, in source order.
		Argument:Vec<Expression>,
	},

	/// Call one qualified intrinsic the vocabulary names.
	Intrinsic {
		/// Which intrinsic.
		Intrinsic:Intrinsic,

		/// The arguments, in source order.
		Argument:Vec<Expression>,
	},

	/// Construct a carried type from its fields: `new Type(..)`.
	///
	/// The arguments map onto the projected field order, because that is the
	/// only mapping the projection can prove: the upstream constructor assigns
	/// its parameters to fields in declaration order, and a constructor that
	/// does anything else is refused rather than assumed.
	Construct {
		/// The type being constructed.
		Type:String,

		/// The field values, in the projected field order.
		Argument:Vec<Expression>,
	},
}

/// One named value in a record literal.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct RecordField {

	/// The key, in upstream spelling.
	pub Name:String,

	/// The value.
	pub Value:Expression,
}

/// An arithmetic operation the consumer has a lowering for.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arithmetic {

	/// `a + b` over signed or literal operands.
	Add,

	/// `a - b` over signed or literal operands.
	Subtract,

	/// `a * b` over either numeric domain.
	Multiply,

	/// `a + b` over unsigned operands, saturating at the domain edge.
	SaturatingAdd,

	/// `a - b` over unsigned operands, saturating at zero.
	SaturatingSubtract,
}

/// A qualified intrinsic the consumer has a lowering for.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intrinsic {

	/// `Math.max(a, b)`
	Max,

	/// `Math.min(a, b)`
	Min,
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

	/// How many symbols the producer saw (fields, operations, variants or
	/// one service).
	pub Symbol:usize,

	/// How many symbols were supported (lowered operations, variants or the
	/// service).
	pub Supported:usize,

	/// How many operations were refused; their reasons are in `Note`.
	pub Unsupported:usize,

	/// Everything a reader needs to judge the projection, in order.
	pub Note:Vec<String>,
}
