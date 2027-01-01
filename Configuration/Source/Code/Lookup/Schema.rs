//! # Code::Lookup::Schema: print declarations whose name contains a prefix
//!
//! ## Contract
//!
//! - `Fn(Store:&Path, Rest:&str) -> Result<(), String>`: print declarations
//!   whose name contains the given prefix, with their address.
//!
//! ## Limits
//!
//! - One leaf of `Code::Lookup`; the parent module owns the shared contract.

/// Print declarations whose name contains the given prefix, with their
/// address.
pub(crate) fn Fn(Store:&Path, Rest:&str) -> Result<(), String> {

	let Prefix = Rest.trim().to_lowercase();

	let Rows = super::Rows::Fn(Store)?;

	let Hits:Vec<&Store::Contract::Schema::Type> = Rows
		.iter()
		.filter(|Each| Each.Name.to_lowercase().contains(&Prefix))
		.collect();

	println!("{} declaration(s) matching `{}`", Hits.len(), Rest.trim());

	for Each in Hits.iter().take(20) {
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
