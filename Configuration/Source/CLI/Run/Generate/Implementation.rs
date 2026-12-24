//! # CLI::Run::Generate::Implementation: Refresh the implementation-state ledger.
//!
//! ## Contract
//!
//! - `Fn(<DryRun>, <Check>) -> Type<()>`: the `Implementation` verb: derive the
//!   implementation-state ledger from the committed tables and facts, write it
//!   when it differs, or compare it under `--DryRun`/`--Check`.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is `CLI::Run::Contract::Dispatch::Fn`.
//! - Passes an empty in-flight scope; an active change overlay is not read.

/// Refresh the implementation-state ledger from the committed tables and facts.
pub fn Fn(DryRun:bool, Check:bool) -> Type<()> {
	let LandRoot = Root::Fn::Fn()?;

	let Rendered = crate::Derive::Implementation::Derive::Render::Fn(&LandRoot, &[])
		.map_err(crate::Runtime::Error::Enum::Refused)?;

	let At = LandRoot.join(
		crate::Derive::Implementation::Path::Maintain::LedgerPath::Const,
	);

	let Current = std::fs::read_to_string(&At).unwrap_or_default();

	let Changed = Rendered != Current;

	if Check && Changed {
		eprintln!(
			"implementation: the committed ledger is not what a fresh derivation writes"
		);

		std::process::exit(1);
	}

	if DryRun || Check {
		println!(
			"implementation: {} ({})",
			match Changed {
				true => "would change",

				false => "current",
			},
			At.display()
		);

		return Ok(());
	}

	match Changed {
		true => {
			crate::Derive::Implementation::Derive::Write::Fn(&LandRoot, &[])
				.map_err(crate::Runtime::Error::Enum::Refused)?;

			println!("implementation: updated {}", At.display());
		},

		false => {
			println!("implementation: current {}", At.display());
		},
	}

	Ok(())
}

use crate::Runtime::{Error::Result::Type, Root};
