//! # Derive::Implementation::Parse::ArmLiterals: Every quoted string literal directly followed by `=>` or `|`, ignoring comments.
//!
//! ## Contract
//!
//! - `Fn`: Every quoted string literal directly followed by `=>` or `|` in
//!   code, ignoring line and block comments.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Parse`; the parent module owns the
//!   shared contract.

/// Every quoted string literal directly followed by `=>` or `|`, ignoring
/// comments.
pub(crate) fn Fn(Text:&str) -> BTreeSet<String> {
	let Bytes = Text.as_bytes();

	let mut Out:BTreeSet<String> = BTreeSet::new();

	let mut At = 0usize;

	while At < Bytes.len() {
		if Bytes[At] == b'/' && At + 1 < Bytes.len() {
			match Bytes[At + 1] {
				b'/' => {
					At += 2;

					while At < Bytes.len() && Bytes[At] != b'\n' {
						At += 1;
					}

					continue;
				},

				b'*' => {
					At += 2;

					let mut Depth = 1usize;

					while At < Bytes.len() && Depth > 0 {
						if Bytes[At] == b'/'
							&& At + 1 < Bytes.len()
							&& Bytes[At + 1] == b'*'
						{
							Depth += 1;

							At += 2;
						} else if Bytes[At] == b'*'
							&& At + 1 < Bytes.len()
							&& Bytes[At + 1] == b'/'
						{
							Depth -= 1;

							At += 2;
						} else {
							At += 1;
						}
					}

					continue;
				},

				_ => {},
			}
		}

		if Bytes[At] != b'"' {
			At += 1;

			continue;
		}

		let Start = At + 1;

		let mut End = Start;

		let mut Escaped = false;

		while End < Bytes.len() {
			match Bytes[End] {
				b'\\' if !Escaped => {
					Escaped = true;

					End += 1;
				},

				b'"' if !Escaped => break,

				_ => {
					Escaped = false;

					End += 1;
				},
			}
		}

		if End >= Bytes.len() {
			break;
		}

		let Value = &Text[Start..End];

		let mut Next = End + 1;

		while Next < Bytes.len()
			&& matches!(Bytes[Next], b' ' | b'\t' | b'\r' | b'\n')
		{
			Next += 1;
		}

		if Next < Bytes.len() && matches!(Bytes[Next], b'=' | b'|') {
			Out.insert(Value.to_string());
		}

		At = End + 1;
	}

	Out
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};
