//! # CLI::Run::Generate::FactKeys: derive or check the fact-derived key tables
//!
//! ## Contract
//!
//! - `Fn(Check) -> Type<()>`: the `FactKeys` verb. With `--Check`, compare a
//!   fresh derivation with the committed `Keys.rs` and certificate and write
//!   nothing (refuse when stale); otherwise write changed artifacts atomically.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the derivation lives in
//!   `Derive::FactKeys`.

/// Derive or check the fact-derived key tables.
pub fn Fn(Check:bool) -> Type<()> {
	let LandRoot = Root::Fn::Fn()?;

	if Check {
		// Read-only check: verify facts, never regenerate inside `--Check`.
		crate::Facts::Ensure::Check(&LandRoot)
			.map_err(crate::Runtime::Error::Enum::Refused)?;

		crate::Derive::FactKeys::Check::At::Fn(&LandRoot)
			.map_err(crate::Runtime::Error::Enum::Refused)?;

		println!("fact keys: current");

		return Ok(());
	}

	// A plain generator run refreshes stale facts through the existing Rest
	// generator before deriving.
	crate::Facts::Ensure::Auto(&LandRoot)
		.map_err(crate::Runtime::Error::Enum::Refused)?;

	let Changed = crate::Derive::FactKeys::Write::Fn(&LandRoot)
		.map_err(crate::Runtime::Error::Enum::Refused)?;

	println!("fact keys: {Changed} artifact(s) changed");

	Ok(())
}

use crate::Runtime::{Error::Result::Type, Root};
