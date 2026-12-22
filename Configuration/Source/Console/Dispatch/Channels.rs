//! # Console::Dispatch::Channels: derived VSCode channels
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `channels`
//!   Console command: derived VSCode channels.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

use std::path::Path;

/// Derived VSCode channels.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	for Each in
		crate::Build::Fact::Read(&Path, "channels", Store::Channel::Read)?
	{
		println!(
			"{:<32} {:<24} {:<8} {}",

			Each.ID, Each.Service, Each.Side, Each.Module
		);
	}

	Ok(())
}
