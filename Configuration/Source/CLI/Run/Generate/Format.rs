//! # CLI::Run::Generate::Format: Format the tree: line endings, Markdown tables and four programs.
//!
//! ## Contract
//!
//! - `Fn(<Only>, <DryRun>) -> Type<()>`: the `Format` verb: Format the tree:
//!   line endings, Markdown tables and four programs.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Format the tree: line endings, Markdown tables and four programs.
pub fn Fn(
	Only:Option<Vec<crate::Format::Kind::Enum>>,

	DryRun:bool,
) -> Type<()> {
	let LandRoot = Root::Fn::Fn()?;

	crate::Format::Model::Run::Fn(&LandRoot, Only, DryRun)
}

use ::Generator::Runtime::Error::Result::Type;
use crate::Runtime::Root;
