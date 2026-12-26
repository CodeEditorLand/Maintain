//! # Console::Dispatch::Reduce::Feature: one feature with its rails resolved to states
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `feature`
//!   Console command: one feature with its rails resolved to states.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// One feature with its rails resolved to states.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	if Words.len() < 2 {
		println!("usage: feature <id>");

		return Ok(());
	}

	let Rows = M!(Store::Contract::Feature::Read(&Path) |> Default);

	let One =
		M!(Let_Some(Rows.iter().find(|Each| Each.ID == Words[1]), One, {
			println!("feature `{}` is absent", Words[1]);

			return Ok(());
		}));

	let Rails = M!(Store::Flow::Rail::Read(&Path) |> Default);

	let States:Vec<String> = One
		.Rails
		.iter()
		.map(|Rail| {
			let State = Rails
				.iter()
				.find(|Each| Each.ID == *Rail)
				.map(|Each| Each.State.clone())
				.unwrap_or_else(|| String::from("absent"));

			format!("{}={State}", Rail)
		})
		.collect();

	println!(
		"{} element={} capability={} reducer={} macro={} checks={} \
		 type={} rails=[{}]",
		One.ID,

		One.Element,

		One.Capability,

		One.Reducer,

		One.Macro,

		One.Checks.join(","),

		if One.Type.is_empty() { "hole" } else { &One.Type },

		States.join(", ")
	);

	Ok(())
}

use std::path::Path;
