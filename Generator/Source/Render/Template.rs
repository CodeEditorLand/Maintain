//! # Render::Template: fill named slots in one real template asset
//!
//! ## Contract
//!
//! - `Fill(Text, Values) -> String`: copy `Text` while replacing every
//!   `__LAND_TEMPLATE_<Name>__` slot whose `<Name>` matches a `Values` key with
//!   that value (mechanism: one left-to-right scan).
//! - `MUST` never rescan an inserted value, so generated code or data that
//!   happens to contain a slot spelling is emitted unchanged.
//! - `MUST` keep an unknown slot verbatim so a missing value is visible in the
//!   rendered artifact.
//!
//! ## Limits
//!
//! - Pure build-time text projection; no escaping, evaluation or runtime use.
//! - Slot names are ASCII; values are emitted verbatim.

#[cfg(test)]
mod Tests;

/// Prefix that opens one template slot.
const Open: &str = "__LAND_TEMPLATE_";

/// Suffix that closes one template slot.
const Close: &str = "__";

/// Fill every known named slot in `Text` from `Values`.
pub fn Fill(Text: &str, Values: &[(&str, &str)]) -> String {
	let mut Out = String::with_capacity(Text.len());

	let mut Rest = Text;

	while let Some(Start) = Rest.find(Open) {
		Out.push_str(&Rest[..Start]);

		let After = &Rest[Start + Open.len()..];

		let Some(End) = After.find(Close) else {
			Out.push_str(&Rest[Start..]);

			Rest = "";

			break;
		};

		let Name = &After[..End];

		match Values.iter().find(|(Key, _)| *Key == Name) {
			Some((_, Value)) => Out.push_str(Value),

			None => {
				Out.push_str(Open);

				Out.push_str(Name);

				Out.push_str(Close);
			},
		}

		Rest = &After[End + Close.len()..];
	}

	Out.push_str(Rest);

	Out
}
