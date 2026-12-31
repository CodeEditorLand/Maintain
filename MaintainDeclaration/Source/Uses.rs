//! # MaintainDeclaration::Uses: sealed doors for tools the Console declares a Need for
//!
//! ## Contract
//!
//! - `Use_ast_grep::TOOL = "ast-grep"`: the tool name the Console declares.
//! - `Use_ast_grep::CRATE = "ast_grep"`: the crate spelling behind the tool.
//! - `Use_ast_grep::Token`: a sealed brand proving the tool was declared
//!   (mechanism: its field is private to `sealed`, so only `New` constructs
//!   it).
//! - `Use_ast_grep::New() -> Token`: the only constructor.
//! - `MUST NOT` expose a door for any tool not declared here (mechanism: no
//!   module exists for it, so no `Token` can be produced).
//!
//! ## Limits
//!
//! - Declaration only: no Console `Need` resolution or tool invocation lives
//!   here.
//!
//! Cohesive mechanism: `Use_ast_grep` owns the sealed token, its two names and
//! the only constructor; splitting would expose the brand.

/// The sealed door for the `ast-grep` tool.
#[allow(dead_code)]
pub mod Use_ast_grep {
	/// The brand type only this module can construct.
	mod sealed {
		/// The unnameable token field that seals `Token`.
		pub struct Brand;
	}

	/// The tool name the Console declares.
	pub const TOOL: &str = "ast-grep";

	/// The crate spelling behind the tool.
	pub const CRATE: &str = "ast_grep";

	/// Proof that the tool was declared; construct through `New`.
	pub struct Token(sealed::Brand);

	/// The only constructor; the private brand field seals `Token` to this
	/// module.
	pub fn New() -> Token { Token(sealed::Brand) }
}
