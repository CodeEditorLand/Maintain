//! # Script::Release::Updater::Decode::Minisign_Key_ID: Extract the minisign algorithm and key id from a decoded key or signature.

/// Extract the minisign algorithm and key id from a decoded key or signature.
///
/// Tauri stores a base64 encoding of the minisign text box (the box itself
/// carries a base64 key/signature line); the raw binary key/signature is also
/// accepted so a hand-written value in either form is understood.
pub(crate) fn Fn(Decoded:&[u8]) -> Option<([u8; 2], [u8; 8])> {
	let Raw:Vec<u8> = match std::str::from_utf8(Decoded) {
		Ok(Text) if Text.contains("untrusted comment:") => {
			crate::Script::Release::Updater::Decode::Decode_Base64::Fn(
				Text.lines().nth(1)?,
			)?
		},

		_ => Decoded.to_vec(),
	};

	if Raw.len() < 10 {
		return None;
	}

	let Algorithm = [Raw[0], Raw[1]];

	if !matches!(Algorithm, [b'E', b'd'] | [b'E', b'D'] | [b'S', b'L']) {
		return None;
	}

	let mut KeyID = [0u8; 8];

	KeyID.copy_from_slice(&Raw[2..10]);

	Some((Algorithm, KeyID))
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Command;
