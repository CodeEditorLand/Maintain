//! # Console::Dispatch::Graph::Route: one route with its rail state
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `route`
//!   Console command: one route with its rail state.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// One route with its rail state.
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	if Words.len() < 2 {
		println!("usage: route <command>");

		return Ok(());
	}

	let Rows = Store::Contract::Route::Read(&Path)?;

	let One =
		M!(Let_Some(Rows.iter().find(|Each| Each.Command == Words[1]), One, {
			println!("route `{}` is absent", Words[1]);

			return Ok(());
		}));

	let Rails = M!(Store::Flow::Rail::Read(&Path) |> Default);

	let Rail = Rails
		.iter()
		.find(|Each| Each.ID == format!("Route/{}", One.Command))
		.map(|Each| Each.State.clone())
		.unwrap_or_else(|| String::from("absent"));

	println!(
		"{} handler={} owner={} capability={} state={} rail={}",
		One.Command, One.Handler, One.Owner, One.Capability, One.State, Rail
	);

	Ok(())
}

use std::path::Path;
