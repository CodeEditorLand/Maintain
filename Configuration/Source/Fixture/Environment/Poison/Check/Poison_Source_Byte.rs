//! # Fixture::Environment::Poison::Check::Poison_Source_Byte: One appended source byte changes the digest the environment compares.
//!
//! ## Contract
//!
//! - `Fn`: One appended source byte changes the digest the environment
//!   compares.
//!
//! ## Limits
//!
//! - One leaf of `Fixture::Environment::Poison::Check`; the parent module owns
//!   the shared contract.

/// One appended source byte changes the digest the environment compares.
pub fn Fn(StorePath:&Path, SourceRoot:&Path) -> Result<(), String> {

	if !StorePath.exists() {
		return Ok(());
	}

	let Row = Store::Contract::Channel::Read(StorePath)
		.map_err(|Each| format!("channels read: {Each}"))?
		.into_iter()
		.find(|Each| Each.SourceSHA256.is_some() && !Each.Module.is_empty());

	let Some(Row) = Row else {
		return Ok(());
	};

	let Bytes = std::fs::read(SourceRoot.join(&Row.Module))
		.map_err(|Each| format!("module read: {Each}"))?;

	let Real = crate::Fixture::Environment::Verify::SHA::Fn(&Bytes);

	if Real != Row.SourceSHA256.as_ref().expect("digest").clone() {
		return Err(format!(
			"channel {} recorded digest does not match the source",

			Row.ID
		));
	}

	let mut Poisoned = Bytes.clone();

	Poisoned.push(b' ');

	if crate::Fixture::Environment::Verify::SHA::Fn(&Poisoned) == Real {
		return Err(String::from(
			"one appended byte did not change the source digest",
		));
	}

	Ok(())
}

use std::path::Path;
