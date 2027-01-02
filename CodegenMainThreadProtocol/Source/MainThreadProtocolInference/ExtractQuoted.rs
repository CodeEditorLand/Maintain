//! # CodegenMainThreadProtocol::MainThreadProtocolInference::ExtractQuoted: one helper leaf of MainThread protocol inference
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `MainThreadProtocolInference::ExtractQuoted` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

pub(super) fn Fn(Text: &str) -> Vec<String> {
	let Chars: Vec<char> = Text.chars().collect();

	let mut Out: Vec<String> = Vec::new();

	let mut Position = 0usize;

	while Position < Chars.len() {
		let Character = Chars[Position];

		let Next = Chars.get(Position + 1).copied();

		if Character == '/' && Next == Some('/') {
			Position += 2;

			while Position < Chars.len() && Chars[Position] != '\n' {
				Position += 1;
			}

			continue;
		}

		if Character == '/' && Next == Some('*') {
			Position += 2;

			while Position + 1 < Chars.len() {
				if Chars[Position] == '*' && Chars[Position + 1] == '/' {
					Position += 2;

					break;
				}

				Position += 1;
			}

			continue;
		}

		if Character == '\'' {
			let Closing = if Next == Some('\\') {
				Chars
					.get(Position + 2)
					.copied()
					.zip(Chars.get(Position + 3).copied())
					.filter(|(_, End)| *End == '\'')
					.map(|_| Position + 3)
			} else if Chars.get(Position + 2).copied() == Some('\'') {
				Some(Position + 2)
			} else {
				None
			};

			Position = Closing.map(|End| End + 1).unwrap_or(Position + 1);

			continue;
		}

		if Character == 'r' {
			let mut Hashes = 0usize;

			while Chars.get(Position + 1 + Hashes).copied() == Some('#') {
				Hashes += 1;
			}

			if Chars.get(Position + 1 + Hashes).copied() == Some('"') {
				let Start = Position + 2 + Hashes;

				let mut End = Start;

				let mut Found = None;

				while End < Chars.len() {
					if Chars[End] == '"' {
						let mut Matched = true;

						for Offset in 1..=Hashes {
							if Chars.get(End + Offset).copied() != Some('#') {
								Matched = false;

								break;
							}
						}

						if Matched {
							Found = Some(End);

							break;
						}
					}

					End += 1;
				}

				if let Some(End) = Found {
					Out.push(Chars[Start..End].iter().collect());

					Position = End + 1 + Hashes;

					continue;
				}
			}
		}

		if Character != '"' {
			Position += 1;

			continue;
		}

		let mut Current = String::new();

		let mut Escaped = false;

		Position += 1;

		while Position < Chars.len() {
			let Next = Chars[Position];

			Position += 1;

			if Escaped {
				Current.push(match Next {
					'n' => '\n',
					't' => '\t',
					'r' => '\r',
					Other => Other,
				});

				Escaped = false;

				continue;
			}

			if Next == '\\' {
				Escaped = true;

				continue;
			}

			if Next == '"' {
				break;
			}

			Current.push(Next);
		}

		Out.push(Current);
	}

	Out
}


use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;
