//! # Script::Build::Capture::Support::Hex: One byte slice as lowercase hex, cut to thirty-two digits.

/// One byte slice as lowercase hex, cut to thirty-two digits.
pub(crate) fn Fn(Bytes:&[u8]) -> String {

	let Out = Hosted::Hex::Fn(Bytes);

	match Out.len() >= 32 {
		true => Out[..32].to_string(),

		false => Out,
	}
}

use std::io::Read;
