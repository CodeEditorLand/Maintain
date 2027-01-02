//! # ValidateModel::Parse::TypeScript::Environment::Environment_Kind: leaf

/// How an `import.meta.env` access was spelled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {
	/// `import.meta.env` with no member access.
	Bare,

	/// `import.meta.env.KEY`.
	Dot,

	/// `import.meta.env["KEY"]`.
	Bracket,

	/// `import.meta.env[expr]`.
	Dynamic,
}
