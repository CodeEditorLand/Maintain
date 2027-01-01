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
	Operation:Option<::DocumentationCore::Verb::DocumentationVerb>,

	Only:Vec<String>,

	DryRun:bool,

	Full:bool,

	Release:bool,
) -> ErrorResultType<()> {

	let LandRoot = Root::Fn::Fn()?;

	let Operation = M!(Take_Some_Or(
		Operation,

		Chosen,

		::DocumentationCore::Verb::DocumentationVerb::Render
	));

	crate::Documentation::Run::Fn(
		&LandRoot,

		Operation,

		&Only,

		DryRun,

		Full || Release,
	)
}

use ::Generator::Runtime::Error::Result::ErrorResultType;

use ::Runtime::Root;
