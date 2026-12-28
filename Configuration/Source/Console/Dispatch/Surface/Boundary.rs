//! # Console::Dispatch::Surface::Boundary: one service boundary: channels, proxies, schemas, holes
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `boundary`
//!   Console command: one service boundary: channels, proxies, schemas, holes.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// One service boundary: channels, proxies, schemas, holes.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Name = M!(Let_Some(Words.get(1), Name, {
		println!("usage: boundary <Service>");

		return Ok(());
	}));

	match Store::Interface::Boundary::Read(&Path)?
		.into_iter()
		.find(|Each| Each.Service == *Name)

	{
		Some(One) => {
			println!(
				"{} channels={} proxies={} schemas={} holes={}",

				One.Service,

				One.Channels.join(","),

				One.Proxies.join(","),

				One.Schemas.join(","),

				One.Holes
			);
		},

		None => println!("boundary: '{Name}' is absent"),
	}

	Ok(())
}

use std::path::Path;
