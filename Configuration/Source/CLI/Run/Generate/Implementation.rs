//! # CLI::Run::Generate::Implementation: Refresh the implementation-state rows.
//!
//! ## Contract
//!
//! - `Fn(<DryRun>, <Check>) -> Type<()>`: the `Implementation` verb: derive the
//!   implementation-state ledger from the committed tables and facts, publish
//!   the typed `Derived::ImplementationState` rows to `Target/Knowledge.redb`
//!   when they differ, or compare them under `--DryRun`/`--Check`.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.
//! - Passes an empty in-flight scope; an active change overlay is not read.

/// Refresh the implementation-state rows from the committed tables and facts.
pub fn Fn(DryRun:bool, Check:bool) -> Type<()> {
	let LandRoot = Root::Fn::Fn()?;

	let Store_Path =
		LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Ledger = crate::Derive::Implementation::Derive::Fn::Fn(&LandRoot, &[])
		.map_err(crate::Runtime::Error::Enum::Refused)?;

	let mut Fresh = crate::Derive::Implementation::Derive::Rows::Fn(&Ledger);

	Fresh.sort_by(|Left, Right| Left.Key.cmp(&Right.Key));

	let Changed = Store::Derived::Read::Fn(
		&Store_Path,
		Store::Derived::Kind::Enum::ImplementationState,
	)
	.unwrap_or_default()
		!= Fresh;

	if Check && Changed {
		eprintln!(
			"implementation: the stored implementation-state rows are not what \
			 a fresh derivation publishes"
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
			Store_Path.display()
		);

		return Ok(());
	}

	match Changed {
		true => {
			crate::Derive::Implementation::Derive::Write::Fn(&LandRoot, &[])
				.map_err(crate::Runtime::Error::Enum::Refused)?;

			println!("implementation: updated {}", Store_Path.display());
		},

		false => {
			println!("implementation: current {}", Store_Path.display());
		},
	}

	Ok(())
}

use crate::Runtime::{Error::Result::Type, Root};
