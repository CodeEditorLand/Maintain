//! # CLI::Run::Generate::Facts: verify or refresh the Rest fact tree
//!
//! ## Contract
//!
//! - `Fn(Check) -> Type<()>`: the `Facts` verb.
//!   - `Maintain Facts`: ensure freshness (`Facts::Ensure::Auto`); when stale
//!     it runs the existing Rest generator and re-verifies, printing whether
//!     facts were regenerated or already current.
//!   - `Maintain Facts --Check`: read-only verification
//!     (`Facts::Ensure::Check`); refuses stale facts with the exact
//!     regeneration instruction and writes nothing.
//! - Refuses a missing Rest binary, a failed generator run or facts that stay
//!   stale as `Runtime::Error::Enum::Refused`.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the freshness logic lives in `Facts`.
//! - Never runs cargo; the Rest binary must already be built.

/// Verify or refresh the Rest fact tree.
pub fn Fn(Check:bool) -> Type<()> {
	let LandRoot = Root::Fn::Fn()?;

	if Check {
		crate::Facts::Ensure::Check(&LandRoot)
			.map_err(crate::Runtime::Error::Enum::Refused)?;

		println!("facts: fresh");

		return Ok(());
	}

	let Outcome = crate::Facts::Ensure::Auto(&LandRoot)
		.map_err(crate::Runtime::Error::Enum::Refused)?;

	println!(
		"facts: {}",
		match Outcome.Regenerated {
			true => "regenerated",

			false => "current",
		}
	);

	Ok(())
}

use crate::Runtime::{Error::Result::Type, Root};
