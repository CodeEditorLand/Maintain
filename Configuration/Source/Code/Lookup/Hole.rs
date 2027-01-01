//! # Code::Lookup::Hole: print declarations whose name contains a prefix
//!
//! ## Contract
//!
//! - `Fn(Store:&Path, Rest:&str) -> Result<(), String>`: print declarations
//!   whose name contains the given prefix as hole candidates.
//!
//! ## Limits
//!
//! - One leaf of `Code::Lookup`; the parent module owns the shared contract.

/// Print declarations whose name contains the given prefix as hole candidates.
pub(crate) fn Fn(Store:&Path, Rest:&str) -> Result<(), String> {

	let Prefix = Rest.trim();

	if Prefix.is_empty() {
		println!("usage: hole <prefix>");

		return Ok(());
	}

	let Lower = Prefix.to_lowercase();

	let Rows = super::Rows::Fn(Store)?;

	let Hits:Vec<&Store::Contract::Schema::Type> = Rows
		.iter()
		.filter(|Each| Each.Name.to_lowercase().contains(&Lower))
		.collect();

	if Hits.is_empty() {
		println!("hole: no declaration matches `{Prefix}`");

		return Ok(());
	}

	println!("hole `{Prefix}?` → {} candidate(s)", Hits.len());

	for Each in Hits.iter().take(12) {
		println!(
			"  {:<10} {:<36} {}:{}",

			Each.Kind,

			Each.Name,

			Each.Module,

			Each.Line.unwrap_or(0)
		);
	}

	Ok(())
}

use std::path::Path;
