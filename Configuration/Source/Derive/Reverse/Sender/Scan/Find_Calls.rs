//! # Derive::Reverse::Sender::Scan::Find_Calls: Find calls matching `Pattern` and split their top-level arguments.
//!
//! ## Contract
//!
//! - `Fn`: Find calls matching `Pattern` and split their top-level arguments.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Reverse::Sender::Scan`; the parent module owns the
//!   shared contract.

use regex::Regex;

use crate::Derive::Reverse::Sender::Call::Struct as Call;
use crate::Derive::Reverse::Sender::Scan::Preceding_Chars::Fn as Preceding_Chars;

/// Find calls matching `Pattern` and split their top-level arguments.
pub(crate) fn Fn(Text:&str, Pattern:&Regex) -> Vec<Call> {
	let mut Out:Vec<Call> = Vec::new();

	for Found in Pattern.find_iter(Text) {
		let Index = Found.start();

		let Preceding = Preceding_Chars(Text, Index, 8);

		let Trimmed = Preceding.trim_end();

		if Trimmed.ends_with("fn") && Trimmed.len() < Preceding.len() {
			continue;
		}

		let Open = match Text[Index..].find('(') {
			Some(Offset) => Index + Offset,

			None => continue,
		};

		let mut Depth:i32 = 0;

		let mut In_String = false;

		let mut Arg_Start = Open + 1;

		let mut Args:Vec<String> = Vec::new();

		let mut Cursor = Open;

		while Cursor < Text.len() {
			let Char = Text[Cursor..].chars().next().unwrap();

			let Length = Char.len_utf8();

			if In_String {
				if Char == '\\' {
					Cursor += Length;

					if Cursor < Text.len() {
						let Escaped = Text[Cursor..].chars().next().unwrap();

						Cursor += Escaped.len_utf8();
					}

					continue;
				}

				if Char == '"' {
					In_String = false;
				}

				Cursor += Length;

				continue;
			}

			if Char == '"' {
				In_String = true;

				Cursor += Length;

				continue;
			}

			if Char == '(' || Char == '[' || Char == '{' {
				Depth += 1;

				if Depth == 1 && Char == '(' {
					Arg_Start = Cursor + Length;
				}

				Cursor += Length;

				continue;
			}

			if Char == ')' || Char == ']' || Char == '}' {
				Depth -= 1;

				if Depth == 0 && Char == ')' {
					Args.push(Text[Arg_Start..Cursor].to_string());

					break;
				}

				Cursor += Length;

				continue;
			}

			if Char == ',' && Depth == 1 {
				Args.push(Text[Arg_Start..Cursor].to_string());

				Arg_Start = Cursor + Length;
			}

			Cursor += Length;
		}

		let Name = Found
			.as_str()
			.trim_end_matches(|Each:char| Each == '(' || Each.is_whitespace())
			.to_string();

		Out.push(Call { Name, Index, Args });
	}

	Out
}
