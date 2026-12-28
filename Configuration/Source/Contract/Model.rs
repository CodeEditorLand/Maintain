//! # Contract::Model: typed cross-language schema and derivation output
//!
//! ## Contract
//!
//! - `Type_Def` is one authored contract type: a `struct` with named `Fields`
//!   or a `tuple` with positional `Items`. Every field carries its wire `Name`
//!   (camelCase), a `Type_Expr`, `Optional`/`Nullable` flags, decode-only
//!   `Alias` spellings and its documentation.
//! - `Type_Expr` is a primitive (`string`, `number`, `boolean`, `json`), a
//!   named `Ref` or an `Array` of another expression.
//! - `Pin` names the authoritative location a type is checked against
//!   (`upstream-type`, `upstream-tuple`, `emit-keys`, `rust-dto`).
//! - `Output` is the typed, serde-round-trippable result of the derivation:
//!   schema tag, canonical schema digest, authored types, artifact paths, the
//!   pass/error check rows and the error problem list.
//!
//! ## Limits
//!
//! - Pure data; parsing, validation, rendering and pin checking live in the
//!   sibling modules.

/// Stable schema tag of the cross-language derivation.
pub const Output_Schema:&str = "Land.CrossLanguage/1";

/// One wire type expression.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum Type_Expr {

	/// Primitive spelling (`string`, `number`, `boolean` or `json`).
	Primitive(String),

	/// Reference to another authored type.
	Ref {
		#[serde(rename = "Ref")]
		Ref:String,
	},

	/// Array of another expression.
	Array {
		#[serde(rename = "Array")]
		Array:Box<Type_Expr>,
	},
}

/// One named struct field or one positional tuple slot.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Field {

	/// Wire name (camelCase for struct fields, slot label for tuple items).
	pub Name:String,

	/// Wire type expression.
	pub Type:Type_Expr,

	/// Whether the field may be omitted on the wire.
	#[serde(default)]
	pub Optional:bool,

	/// Whether the field may carry `null` on the wire.
	#[serde(default)]
	pub Nullable:bool,

	/// Decode-only historical spellings accepted in addition to `Name`.
	#[serde(default)]
	pub Alias:Vec<String>,

	/// Documentation emitted on the generated TS and Rust declarations.
	#[serde(default)]
	pub Doc:String,
}

/// One authoritative location a type is checked against.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Pin {

	/// Pin kind: `upstream-type`, `upstream-tuple`, `emit-keys` or `rust-dto`.
	pub Kind:String,

	/// Repository-relative file holding the authoritative declaration.
	#[serde(default)]
	pub File:String,

	/// Upstream declaration name (`upstream-type`/`upstream-tuple`).
	#[serde(default)]
	pub Name:String,

	/// Anchor text locating the emitted payload (`emit-keys`).
	#[serde(default)]
	pub Anchor:String,
}

/// One authored cross-language type.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Type_Def {

	/// Generated TS/Rust type name.
	pub Name:String,

	/// Owning contract family (`StatusBar`, `SourceControl`, `Storage`).
	pub Contract:String,

	/// `struct` or `tuple`.
	pub Kind:String,

	/// Type documentation emitted above the declaration.
	#[serde(default)]
	pub Doc:String,

	/// Authoritative declarations this type is checked against.
	#[serde(default)]
	pub Pins:Vec<Pin>,

	/// Named fields of a `struct`.
	#[serde(default)]
	pub Fields:Vec<Field>,

	/// Positional items of a `tuple`.
	#[serde(default)]
	pub Items:Vec<Field>,
}

/// Repository-relative artifact paths declared by the schema.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Outputs {

	/// Generated TypeScript codec module path.
	#[serde(rename = "TypeScript")]
	pub TypeScript:String,

	/// Generated Rust DTO module path.
	#[serde(rename = "Rust")]
	pub Rust:String,
}

/// Typed output of the cross-language contract derivation.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Output {

	/// Schema tag (`Land.CrossLanguage/1`).
	pub Schema:String,

	/// SHA-256 of the canonical authored schema text.
	pub Source_Digest:String,

	/// Authored contract types in schema order.
	pub Types:Vec<Type_Def>,

	/// Generated TypeScript artifact path.
	pub TypeScript_Path:String,

	/// Generated Rust artifact path.
	pub Rust_Path:String,

	/// One check row per schema invariant and per drift pin.
	pub Checks:Vec<crate::Tools::Derive::CheckRow>,

	/// Every error row's message, in check order.
	pub Problems:Vec<String>,
}
