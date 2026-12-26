//! # Console::Dispatch::VSCode::Proxies: derived VSCode proxies
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `proxies`
//!   Console command: derived VSCode proxies.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Derived VSCode proxies.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Rows = crate::Build::Contract::Fact::Read::Fn(
		&Path,

		"proxies",

		Store::Contract::Proxy::Read,
	)?;

	println!("{} proxy(s)", Rows.len());

	for Each in Rows.iter().take(12) {
		println!("  {:<36} {}", Each.ID, Each.Interface);
	}

	Ok(())
}

use std::path::Path;
