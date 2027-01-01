//! # CLI::Run::Generate::Implementation: Refresh the implementation-state rows.
//!
//! ## Contract
//!
//! - `Fn(<DryRun>, <Check>) -> Type<()>`: the `Implementation` verb:
//!   - Without `--DryRun`/`--Check`, refresh through
//!     `Implementation::Derive::Rows::Publish`, the `Maintain.Implementation`
//!     stage owner, which probes the declared `Hosted::Stage::Cache` identity
//!     before deriving. A hit prints `current` and skips the derivation scan; a
//!     miss derives the ledger from the committed tables and facts, replaces
//!     the typed `Derived::ImplementationState` rows in `Target/Knowledge.redb`
//!     and prints `updated`.
//!   - With `--DryRun` or `--Check`, always derive the ledger fresh, project
//!     the rows and compare them with the stored kind: a difference prints
//!     `would change` (and `--Check` exits 1); an equal kind prints `current`.
//!     Verification never accepts a cached pass.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.
//! - Passes an empty in-flight scope; an active change overlay is not read.
//! - The stage cache is owned by `Hosted::Stage::Cache` and the declared input
//!   identity by `Implementation::Declared`; this handler adds no cache and no
//!   second derivation.

/// Refresh the implementation-state rows from the committed tables and facts.
pub fn Fn(DryRun:bool, Check:bool) -> ErrorResultType<()> {

	let LandRoot = Root::Fn::Fn()?;

	let Store_Path =
		LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

	if DryRun || Check {
		let Changed = Compare(&LandRoot, &Store_Path)?;

		if Check && Changed {
			eprintln!(
				"implementation: the stored implementation-state rows are not \
				 what a fresh derivation publishes"
			);

			std::process::exit(1);
		}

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

	match Refresh(&LandRoot)
		.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?
	{
		0 => println!("implementation: current {}", Store_Path.display()),

		_ => println!("implementation: updated {}", Store_Path.display()),
	}

	Ok(())
}

/// Derive the ledger fresh and report whether the stored kind differs.
fn Compare(LandRoot:&Path, Store_Path:&Path) -> ErrorResultType<bool> {

	let Ledger = ::Implementation::Derive::Fn::Fn(LandRoot, &[])
		.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

	let mut Fresh = ::Implementation::Derive::Rows::Fn(&Ledger);

	Fresh.sort_by(|Left, Right| Left.Key.cmp(&Right.Key));

	let Stored = Store::Derived::Read::Fn(
		Store_Path,

		Store::Derived::Kind::DerivedKindEnum::ImplementationState,
	)
	.unwrap_or_default();

	Ok(Stored != Fresh)
}

/// Refresh the stored rows through the stage-cache owner; `Ok(0)` is a hit.
fn Refresh(LandRoot:&Path) -> Result<usize, String> {

	::Implementation::Derive::Rows::Publish(LandRoot, &[])
}

#[cfg(test)]
#[path = "../../../../../Test/Implementation/Cache.rs"]
mod Test;

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;

use ::Runtime::Root;
