//! # Console::Dispatch::Action::Emulate: cfg flags + route rails the build would use
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `emulate`
//!   Console command: cfg flags + route rails the build would use.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Cfg flags + route rails the build would use.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Rails = M!(Store::Flow::Rail::Read(&Path) |> Default);

	let Subscriptions =
		M!(Store::Projection::Subscription::Read(&Path) |> Default);

	println!("cfg flags:");

	print!(
		"{}",

		Store::Build::Emit::Cfg_Flags_From::Fn(&Rails, &Subscriptions)
	);

	for Each in Rails.iter().filter(|Each| Each.ID.starts_with("Route/")) {
		println!(
			"route {:<44} {}",

			Each.ID.trim_start_matches("Route/"),

			Each.State
		);
	}

	Ok(())
}

use std::path::Path;
