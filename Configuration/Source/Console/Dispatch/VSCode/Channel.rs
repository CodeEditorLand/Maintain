//! # Console::Dispatch::VSCode::Channel: one channel (service, side, module:line)
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `channel`
//!   Console command: one channel (service, side, module:line).
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// One channel (service, side, module:line).
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	if Words.len() < 2 {
		println!("usage: channel <id>");

		return Ok(());
	}

	let Rows = crate::Build::Contract::Fact::Read::Fn(
		&Path,

		"channels",

		Store::Contract::Channel::Read,
	)?;

	let Found:Vec<_> = Rows.iter().filter(|Each| Each.ID == Words[1]).collect();

	if Found.is_empty() {
		println!("channel `{}` is absent", Words[1]);
	}

	for Each in Found {
		println!(
			"{} service={} side={} at {}:{}",

			Each.ID,

			Each.Service,

			Each.Side,

			Each.Module,

			Each.Line.unwrap_or(0)
		);
	}

	Ok(())
}

use std::path::Path;
