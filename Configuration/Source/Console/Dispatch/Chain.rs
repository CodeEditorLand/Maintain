//! # Console::Dispatch::Chain: the claim chain with readiness
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `chain`
//!   Console command: the claim chain with readiness.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

use std::path::Path;

/// The claim chain with readiness.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	for (Element, Need) in super::super::Claims(&Path) {
		let Borrowed:Vec<Store::Poll::Need> = Need
			.iter()
			.map(|(From, Kind, Variant)| {
				Store::Poll::Need {
					From:From.as_str(),

					Kind:Kind.as_str(),

					Variant:Variant.as_str(),
				}
			})
			.collect();

		let Verdict = match Store::Poll::Fn(&Path, &Borrowed) {
			Ok(One) if One.Ready => String::from("Ready"),

			Ok(One) => format!("Waiting: {}", One.Waiting.join(", ")),

			Err(Why) => format!("refused: {Why}"),
		};

		let List = Need
			.iter()
			.map(|(From, Kind, _)| format!("{From}/{Kind}"))
			.collect::<Vec<_>>()
			.join(", ");

		println!("{Element} -> [{List}] : {Verdict}");
	}

	Ok(())
}
