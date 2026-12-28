//! # Console::Dispatch::VSCode::Proxy: one proxy (interface, side, module:line)
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `proxy`
//!   Console command: one proxy (interface, side, module:line).
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// One proxy (interface, side, module:line).
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	if Words.len() < 2 {
		println!("usage: proxy <id>");

		return Ok(());
	}

	let Rows = crate::Build::Contract::Fact::Read::Fn(
		&Path,

		"proxies",

		Store::Contract::Proxy::Read,
	)?;

	let Found:Vec<_> = Rows.iter().filter(|Each| Each.ID == Words[1]).collect();

	if Found.is_empty() {
		println!("proxy `{}` is absent", Words[1]);
	}

	for Each in Found {
		println!(
			"{} interface={} side={} at {}:{}",

			Each.ID,

			Each.Interface,

			Each.Side,

			Each.Module,

			Each.Line.unwrap_or(0)
		);
	}

	Ok(())
}

use std::path::Path;
