//! # Fixture::Environment::Poison::Check::Poison_Store_Row: A tampered store row changes the fixture, and an empty id is refused.
//!
//! ## Contract
//!
//! - `Fn`: A tampered store row changes the fixture, and an empty id is refused.
//!
//! ## Limits
//!
//! - One leaf of `Fixture::Environment::Poison::Check`; the parent module owns the shared contract.

/// A tampered store row changes the fixture, and an empty id is refused.
pub fn Fn(StorePath:&Path) -> Result<(), String> {
	if !StorePath.exists() {
		return Ok(());
	}

	Poison_Tamper_Row::Fn(StorePath, Path::new(""))?;

	Poison_Empty_Channel_ID::Fn(StorePath, Path::new(""))?;

	Ok(())
}

use std::path::Path;

use crate::Fixture::Environment::Poison::Detect::Poison_Empty_Channel_ID;
use crate::Fixture::Environment::Poison::Detect::Poison_Tamper_Row;
