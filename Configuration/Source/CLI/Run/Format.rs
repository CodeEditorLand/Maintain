//! # CLI::Run::Format: Format the tree: line endings, Markdown tables and four programs.
//!
//! ## Contract
//!
//! - `Fn(<Only>, <DryRun>) -> Type<()>`: the `Format` verb: Format the tree:
//!   line endings, Markdown tables and four programs.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is `CLI::Run::Fn`.

use crate::Runtime::{Error::Result::Type, Root};

/// Format the tree: line endings, Markdown tables and four programs.
pub fn Fn(
	Only:Option<Vec<crate::Format::Kind::Enum>>,

	DryRun:bool,
) -> Type<()> {

	let LandRoot = Root::Fn()?;

	crate::Format::Run::Fn(&LandRoot, Only, DryRun)
}
