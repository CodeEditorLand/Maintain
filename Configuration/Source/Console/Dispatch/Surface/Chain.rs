//! # Console::Dispatch::Surface::Chain: the claim chain with readiness
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `chain`
//!   Console command: the claim chain with readiness.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// The claim chain with readiness.
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	for (Element, Need) in crate::Console::Support::Claims::Fn(&Path) {
		let Borrowed: Vec<Store::Runtime::Poll::Need::PollNeed> = Need
			.iter()
			.map(|(From, Kind, Variant)| {
				Store::Runtime::Poll::Need::PollNeed {
					From: From.as_str(),

					Kind: Kind.as_str(),

					Variant: Variant.as_str(),
				}
			})
			.collect();

		let Verdict = match Store::Runtime::Poll::Fn(&Path, &Borrowed) {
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

use std::path::Path;
