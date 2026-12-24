//! # Derive::Implementation::Read::Quoted: Read every double-quoted string between `Start` and `End`.
//!
//! ## Contract
//!
//! - `Fn`: Read every double-quoted string between `Start` and `End`.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Read`; the parent module owns the shared contract.

use crate::Derive::Implementation::Derive::Fn::Fn;

/// Read every double-quoted string between `Start` and `End`.
pub(crate) fn Fn(Text:&str, Start:&str, End:&str) -> Vec<String> {
	let Some(Begin) = Text.find(Start) else {
		return Vec::new();
	};

	let Rest = &Text[Begin..];

	let Some(Finish) = Rest.find(End) else {
		return Vec::new();
	};

	let Body = &Rest[..Finish];

	let mut Out:Vec<String> = Vec::new();

	let mut Chars = Body.chars().peekable();

	while let Some(C) = Chars.next() {
		if C != '"' {
			continue;
		}

		let mut Value = String::new();

		let mut Escaped = false;

		for Next in Chars.by_ref() {
			match Next {
				'\\' if !Escaped => Escaped = true,

				'"' if !Escaped => break,

				Other => {
					Value.push(Other);

					Escaped = false;
				},
			}
		}

		Out.push(Value);
	}

	Out
}
