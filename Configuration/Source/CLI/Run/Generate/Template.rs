//! # CLI::Run::Generate::Template: Render every Element's exported template into its Markdown index.
//!
//! ## Contract
//!
//! - `Fn(<DryRun>, <Check>, <Out>) -> Type<()>`: the `Template` verb: Render
//!   every Element's exported template into its Markdown index.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Render every Element's exported template into its Markdown index.
pub fn Fn(DryRun:bool, Check:bool, Out:Option<std::path::PathBuf>) -> Type<()> {
	if Check
		&& crate::Template::Run::Fn::Fn(
			&Root::Fn::Fn()?,
			DryRun || Check,
			Out.as_deref(),
		)? {
		eprintln!(
			"template: an Element index is not what its templates \
			 render"
		);

		std::process::exit(1);
	}

	Ok(())
}

use ::Generator::Runtime::Error::Result::Type;
use crate::Runtime::Root;
