//! # CLI::Run::Generate::Format: Format the tree: line endings, Markdown tables and four programs.
//!
//! ## Contract
//!
//! - `Fn(<Only>, <DryRun>, <Check>) -> Type<()>`: the `Format` verb: Format the
//!   tree: line endings, Markdown tables and four programs.
//! - `Check=true` verifies the generated exclusion mirrors (`.prettierignore`,
//!   `rustfmt.toml`, `.vscode/settings.json`) through
//!   `Format::Exclusion::Project::Fn(&LandRoot, true)` and refuses with the
//!   regeneration command when any mirror differs; it writes nothing and does
//!   not list format targets. `DryRun` keeps its existing target-listing
//!   behavior.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.
//! - Does not check formatted bytes; `Check` owns mirror freshness only (the
//!   TemplateCheck gate and `Maintain Template --Check` cover the same mirrors
//!   plus every other generated template projection).

/// Format the tree: line endings, Markdown tables and four programs.
pub fn Fn(
	Only: Option<Vec<::Format::Kind::FormatKindEnum>>,

	DryRun: bool,

	Check: bool,
) -> ErrorResultType<()> {
	let LandRoot = Root::Fn::Fn()?;

	if Check {
		let Stale = ::Format::Exclusion::Project::Fn(&LandRoot, true)
			.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

		if Stale {
			return Err(
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
					String::from(
						"exclusion mirrors differ from the one Format::Exclusion descriptor (.prettierignore, rustfmt.toml, .vscode/settings.json): run `Maintain Format` (or `Maintain Template`) to regenerate, then `Maintain Format --Check` to confirm",
					),
				),
			);
		}

		return Ok(());
	}

	::Format::Model::Run::Fn(&LandRoot, Only, DryRun)
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Root;
