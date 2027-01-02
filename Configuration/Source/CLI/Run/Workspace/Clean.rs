//! # CLI::Run::Workspace::Clean: reclaim target caches safely
//!
//! ## Contract
//!
//! - `Fn(Options) -> Type<()>`: the `Clean` verb: parse `--Budget`, resolve the
//!   Land root, run `ToolsCore::PruneIncremental::Execute::Fn` and exit with its
//!   code (0 success, 1 failure, 2 active-build refusal).
//! - Dry run by default; only `--Apply` deletes.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.
//! - The cleanup engine lives in `ToolsCore::PruneIncremental`; this handler
//!   only adapts the CLI arguments.

/// Reclaim stale Cargo incremental sessions, target temp entries or caches.
pub fn Fn(
	Options: ::ToolsCore::PruneIncremental::Options::Struct,
) -> ErrorResultType<()> {
	let Root = ::Runtime::Root::Fn::Fn()?;

	let Code = ::ToolsCore::PruneIncremental::Execute::Fn(&Root, &Options);

	if Code != 0 {
		std::process::exit(Code);
	}

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
