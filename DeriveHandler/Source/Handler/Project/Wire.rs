//! # DeriveHandler::Handler::Project::Wire: one handler symbol into the wire name
//!
//! ## Contract
//!
//! - `Fn(Function:&str) -> String`: turn `handle_<namespace>_<action>[_<rest>]`
//!   into `<namespace>:<action>` with the remaining segments camel-cased.
//! - `MUST` keep the first segment after `handle_` verbatim as the namespace
//!   and join the second with `:` (mechanism: `split('_')` and the index
//!   match).
//! - Refuses nothing: a name that does not start with `handle_` is treated as
//!   its own wire name.
//!
//! ## Limits
//!
//! - Does not verify the result against the router's wire set; the caller
//!   decides whether an unknown wire is a warning or an error.
//! - Does not decode digits or acronyms beyond first-character upper-casing of
//!   the trailing segments.

/// Derive the wire name from one `handle_*` symbol.
pub fn Fn(Function: &str) -> String {
	let Stripped =
		M!(Take_Some_Or(Function.strip_prefix("handle_"), Rest, Function));

	let Segments: Vec<&str> = Stripped.split('_').collect();

	let mut Out = String::new();

	for (Index, Segment) in Segments.iter().enumerate() {
		if Index == 0 {
			Out.push_str(Segment);

			continue;
		}

		if Index == 1 {
			Out.push(':');

			Out.push_str(Segment);

			continue;
		}

		let mut Chars = Segment.chars();

		match Chars.next() {
			Some(First) => {
				Out.push(First.to_ascii_uppercase());

				Out.push_str(Chars.as_str());
			},

			None => {},
		}
	}

	Out
}
