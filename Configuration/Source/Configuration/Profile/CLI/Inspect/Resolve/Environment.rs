//! # Configuration::Profile::CLI::Inspect::Resolve::Environment: render one profile resolution as shell assignments
//!
//! ## Contract
//!
//! - `Fn(&Model::Struct) -> String`: one `KEY='VALUE'` line per resolved
//!   environment entry, sorted by key, for a POSIX shell. Every key and value
//!   is single-quoted and an embedded single quote is written as `'\''`, so the
//!   output is safe to `eval` or paste into a shell script.
//!
//! ## Limits
//!
//! - Does not include the Route, description, workbench or features; those are
//!   metadata, not environment values.
//! - Does not print; the caller owns the stream.

/// Render the resolved environment as sorted shell assignments.
pub fn Fn(Model:&super::Model::Struct) -> String {
	let mut Out = String::new();

	for (Key, Value) in &Model.Environment {
		Out.push_str(&Quote(Key));

		Out.push('=');

		Out.push_str(&Quote(Value));

		Out.push('\n');
	}

	Out
}

/// Single-quote one shell word, escaping embedded single quotes.
fn Quote(Word:&str) -> String {
	let mut Out = String::with_capacity(Word.len() + 2);

	Out.push('\'');

	for Each in Word.chars() {
		match Each {
			'\'' => Out.push_str("'\\''"),

			Other => Out.push(Other),
		}
	}

	Out.push('\'');

	Out
}

#[cfg(test)]
mod Tests {
	use super::*;

	/// Environment lines are sorted, quoted and round-trip embedded quotes.
	#[test]
	fn RendersSortedQuotedAssignments() {
		let Model = super::super::Model::Struct {
			Name:String::from("debug"),

			Route:None,

			Description:None,

			Workbench:None,

			Environment:{
				let mut Map = std::collections::BTreeMap::new();

				Map.insert(String::from("Zeta"), String::from("a b"));

				Map.insert(String::from("Alpha"), String::from("it's"));

				Map.insert(String::from("Empty"), String::new());

				Map
			},

			Environment_Declared:true,

			Features:std::collections::BTreeMap::new(),

			Features_Declared:false,
		};

		assert_eq!(
			Fn(&Model),
			"Alpha='it'\\''s'\nEmpty=''\nZeta='a b'\n"
		);
	}
}
