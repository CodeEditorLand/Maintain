//! # CLI::Run::Generate::Template: Render every Element's exported template into its Markdown index.
//!
//! ## Contract
//!
//! - `Fn(<DryRun>, <Check>, <Out>) -> Type<()>`: the `Template` verb: render
//!   every Element's exported template into its Markdown index and the folded
//!   projections through one `Template::Run::Fn` call:
//!   - a write run (`!DryRun && !Check`) writes every changed projection;
//!   - `--DryRun` reports the differences without writing;
//!   - `--Check` reports the differences without writing and exits 1 when any
//!     projection differs.
//! - `MUST` invoke the shared projection in every mode; only the projection's
//!   dry-run flag changes with `DryRun || Check`, so the write run is never
//!   guarded by `Check` (mechanism: `Run`).
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.
//! - `Run` is the explicit-root seam; `Root::Fn::Fn` resolution and the
//!   `--Check` exit status stay in `Fn`.

/// Render every Element's exported template into its Markdown index.
pub fn Fn(
	DryRun: bool,

	Check: bool,

	Out: Option<std::path::PathBuf>,
) -> ErrorResultType<()> {
	let LandRoot = Root::Fn::Fn()?;

	let Changed = Run(&LandRoot, DryRun, Check, Out.as_deref())?;

	if Check && Changed {
		eprintln!(
			"template: generated template projections are not what their \
			 authored sources render"
		);

		std::process::exit(1);
	}

	Ok(())
}

/// Project the templates against an explicit Land root; answer whether any
/// projected artefact changed.
///
/// `--DryRun` and `--Check` ask the shared projection for the comparison only
/// (`DryRun || Check`); a write run lets it write each changed projection.
fn Run(
	LandRoot: &Path,

	DryRun: bool,

	Check: bool,

	Out: Option<&Path>,
) -> ErrorResultType<bool> {
	crate::Template::Run::Fn::Fn(LandRoot, DryRun || Check, Out)
}

#[cfg(test)]
#[path = "../../../../../Test/Template/CLI.rs"]
mod Test;

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Root;
