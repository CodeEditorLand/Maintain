//! # ValidateModel::Parse::TypeScript::Environment::Environment_Access: leaf

/// One `import.meta.env` access in stripped source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Access shape.
	pub Kind: Environment_Kind,

	/// Key for dotted and bracketed-literal accesses.
	pub Key: Option<String>,

	/// Byte offset of `import.meta.env` in the parsed text.
	pub Index: usize,
}

use crate::Parse::TypeScript::Environment::Environment_Kind::Enum as Environment_Kind;
