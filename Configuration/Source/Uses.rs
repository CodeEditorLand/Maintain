//! # Maintain::Uses: sealed doors for tools the Console declares a Need for
//!
//! ## What this is
//!
//! The sealed `Use_ast_grep` door naming the external tool Maintain may call
//! (`ast-grep` / `ast_grep`); the brand token and the only constructor keep the
//! raw crate name inside the wrapper so the Console's `Need` resolves to a
//! declared tool only.
//!
//! ## What it refuses
//!
//! - Any tool name not declared here: no door exists for it, so the `Need`
//!   cannot be opened.

#[allow(dead_code)]
pub mod Use_ast_grep {
	mod sealed {
		pub struct Brand;
	}

	pub const TOOL:&str = "ast-grep";

	pub const CRATE:&str = "ast_grep";

	pub struct Token(sealed::Brand);

	/// The only constructor: inside the sealed module.
	pub fn New() -> Token { Token(sealed::Brand) }
}
