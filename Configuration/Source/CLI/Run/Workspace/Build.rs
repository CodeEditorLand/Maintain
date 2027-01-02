//! # CLI::Run::Workspace::Build: Build Land from a named profile, or from the configuration CLI.
//!
//! ## Contract
//!
//! - `Fn(<Argument>) -> Type<()>`: the `Build` verb: Build Land from a named
//!   profile, or from the configuration CLI.
//! - Opt-in `LAND_BUILD_GC`: when set to `apply`/`1`/`on`/`true`/`yes`/`both`
//!   (or `dry-run`/`dryrun`/`report` for reporting only), a real profile,
//!   variant or flavor build runs incremental `Maintain Clean` before and after
//!   `Build::Driver::CLI::Fn`. Unset/`off`/`0` is the default and deletes
//!   nothing. Hook failures and active-build refusals never fail the build.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Build Land from a named profile, or from the configuration CLI.
pub fn Fn(
	Argument: crate::CLI::Build::Argument::BuildArgumentRow,
) -> ErrorResultType<()> {
	let Gc_Eligible = Argument.Command.is_none()
		&& !Argument.DryRun
		&& (Argument.Profile.is_some()
			|| Argument.Variant.is_some()
			|| Argument.Flavor.is_some());

	if Gc_Eligible {
		if let Ok(Root) = ::Runtime::Root::Fn::Fn() {
			::ToolsCore::PruneIncremental::Run_Build_Gc::Fn(&Root, "pre-build");
		}
	}

	let Outcome =
		crate::Build::Driver::CLI::Fn(&Argument, Argument.Command.clone());

	if Gc_Eligible {
		if let Ok(Root) = ::Runtime::Root::Fn::Fn() {
			::ToolsCore::PruneIncremental::Run_Build_Gc::Fn(&Root, "post-build");
		}
	}

	Outcome
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
