//! # CLI::Run::Generate::Documentation: Build or verify the rustdoc tree of every Element.
//!
//! ## Contract
//!
//! - `Fn(<Operation>, <Only>, <DryRun>, <Full>, <Release>) -> Type<()>`: the
//!   `Documentation` verb: Build or verify the rustdoc tree of every Element.
//!   `--Full` or `--Release` selects uncached full verification for `Verify`.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Build or verify the rustdoc tree of every Element.
pub fn Fn(
	Operation:Option<crate::Documentation::Verb::Enum>,

	Only:Vec<String>,

	DryRun:bool,
	Full:bool,
	Release:bool,
) -> Type<()> {
	let LandRoot = Root::Fn::Fn()?;

	let Operation = M!(Take_Some_Or(
		Operation,
		Chosen,
		crate::Documentation::Verb::Enum::Render
	));

	crate::Documentation::Run::Fn(
		&LandRoot,
		Operation,
		&Only,
		DryRun,
		Full || Release,
	)
}

use ::Generator::Runtime::Error::Result::Type;
use ::Runtime::Root;
