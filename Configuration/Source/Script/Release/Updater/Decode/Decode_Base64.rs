//! # Script::Release::Updater::Decode::Decode_Base64: Decode standard base64 (whitespace ignored); `None` for malformed input.

/// Decode standard base64 (whitespace ignored); `None` for malformed input.
pub(crate) fn Fn(Text:&str) -> Option<Vec<u8>> {
	let Cleaned:Vec<u8> =
		Text.bytes().filter(|Each| !Each.is_ascii_whitespace()).collect();

	if Cleaned.is_empty() || Cleaned.len() % 4 != 0 {
		return None;
	}

	let Digit = |Byte:u8| -> Option<u8> {
		match Byte {
			b'A'..=b'Z' => Some(Byte - b'A'),

			b'a'..=b'z' => Some(Byte - b'a' + 26),

			b'0'..=b'9' => Some(Byte - b'0' + 52),

			b'+' => Some(62),

			b'/' => Some(63),

			_ => None,
		}
	};

	let mut Out:Vec<u8> = Vec::with_capacity(Cleaned.len() / 4 * 3);

	for Chunk in Cleaned.chunks_exact(4) {
		let Pad = Chunk.iter().filter(|Each| **Each == b'=').count();

		if Pad > 2 || Chunk[0] == b'=' || Chunk[1] == b'=' {
			return None;
		}

		if Chunk[2] == b'=' && Chunk[3] != b'=' {
			return None;
		}

		let First = Digit(Chunk[0])?;

		let Second = Digit(Chunk[1])?;

		let Third = if Chunk[2] == b'=' { 0 } else { Digit(Chunk[2])? };

		let Fourth = if Chunk[3] == b'=' { 0 } else { Digit(Chunk[3])? };

		Out.push((First << 2) | (Second >> 4));

		if Pad < 2 {
			Out.push((Second << 4) | (Third >> 2));
		}

		if Pad < 1 {
			Out.push((Third << 6) | Fourth);
		}
	}

	Some(Out)
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Command;
