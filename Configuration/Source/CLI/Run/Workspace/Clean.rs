//! # CLI::Run::Workspace::Clean: reclaim target caches safely
//!
//! ## Contract
//!
//! - `Fn(Options) -> Type<()>`: the `Clean` verb: parse `--Budget`, resolve the
//!   Land root, run `Tools::PruneIncremental::Execute` and exit with its code
//!   (0 success, 1 failure, 2 active-build refusal).
//! - Dry run by default; only `--Apply` deletes.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.
//! - The cleanup engine lives in `Tools::PruneIncremental`; this handler only
//!   adapts the CLI arguments.

/// Reclaim stale Cargo incremental sessions, target temp entries or caches.
pub fn Fn(Options:crate::Tools::PruneIncremental::Options) -> Type<()> {
	let mut Options = Options;

	if let Some(Text) = Options.Budget.take() {
		match crate::Tools::PruneIncremental::Parse_Bytes(&Text) {
			Ok(Bytes) => Options.Budget = Some(Bytes),

			Err(Cause) => {
				eprintln!("error: {Cause}");

				std::process::exit(1);
			},
		}
	}

	let Root = crate::Runtime::Root::Fn::Fn()?;

	let Code = crate::Tools::PruneIncremental::Execute(&Root, &Options);

	if Code != 0 {
		std::process::exit(Code);
	}

	Ok(())
}

use crate::Runtime::Error::Result::Type;
