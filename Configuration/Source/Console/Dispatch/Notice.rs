//! # Console::Dispatch::Notice: claims: element, needs, readiness (optional element filter)
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `notice`
//!   Console command: claims: element, needs, readiness (optional element
//!   filter).
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

use std::path::Path;

/// Claims: element, needs, readiness (optional element filter).
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Filter = Words.get(1).map(|Each| Each.to_lowercase());

	for (Element, Need) in super::super::Claims(&Path) {
		match &Filter {
			Some(Want) => {
				if !Element.to_lowercase().contains(Want) {
					continue;
				}
			},

			None => {},
		}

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

		println!("{Element} needs=[{List}] {Verdict}");
	}

	Ok(())
}
