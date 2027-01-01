//! # Console::Dispatch::Schema::Uses: sealed wrapper modules (the only door to a tool)
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `uses` Console
//!   command: sealed wrapper modules (the only door to a tool).
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Sealed wrapper modules (the only door to a tool).
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	println!("{} use door(s)", 1);

	println!(
		"  {} → module Use_ast_grep crate={} tool={}",

		::MaintainDeclaration::Uses::Use_ast_grep::TOOL,

		::MaintainDeclaration::Uses::Use_ast_grep::CRATE,

		::MaintainDeclaration::Uses::Use_ast_grep::TOOL
	);

	Ok(())
}

use std::path::Path;
