//! # Console::Dispatch::VSCode::Capability: one capability with its rail state, flag and subscription
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `capability`
//!   Console command: one capability with its rail state, flag and
//!   subscription.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// One capability with its rail state, flag and subscription.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	if Words.len() < 2 {
		println!("usage: capability <id>");

		return Ok(());
	}

	let Rows = Store::Contract::Capability::Read(&Path)?;

	let One =
		M!(Let_Some(Rows.iter().find(|Each| Each.ID == Words[1]), One, {
			println!("capability `{}` is absent", Words[1]);

			return Ok(());
		}));

	let Rail = M!(Store::Flow::Rail::Read(&Path) |> Default);

	let State = Rail
		.iter()
		.find(|Each| Each.ID == format!("Capability/{}", One.ID))
		.map(|Each| Each.State.clone())
		.unwrap_or_else(|| String::from("absent"));

	let Flag =
		Compositional::Cfg::Capability::Capability_Name::Fn(&One.Feature);

	let Subscribed =
		M!(Store::Projection::Subscription::Read(&Path) |> Default)
			.iter()
			.any(|Each| Each.Consumer == "Cfg" && Each.Detail == Flag);

	println!(
		"{} provided_by={} compiled={} feature={} rail={} flag={} \
		 subscribed={} tokens={}",
		One.ID,

		One.Provided_By,

		One.Compiled,

		One.Feature,

		State,

		Flag,

		Subscribed,

		One.Tokens.join(",")
	);

	Ok(())
}

use std::path::Path;
