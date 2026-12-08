//! # Identity::Hex: bytes, spelled the one way every digest is spelled
//!
//! ## What this is
//!
//! The lowercase hexadecimal spelling of the bytes it is given.
//!
//! ## Why it exists
//!
//! Every digest in this context ends the same way - 32 bytes that have to
//! become one string - and a digest that is uppercase in one place is a
//! different string in a database, a filename and a comparison. One spelling,
//! written once.
//!
//! ## What it refuses
//!
//! - A hash: this encodes what it is given and never hashes it again, because a
//!   second pass over a digest is a different digest that looks the same
//!   length.
//! - Uppercase: `SHA256` and `sha256` name the same bytes and only one of them
//!   is the spelling here, so a case-insensitive comparison is never needed.
//! - A prefix: `sha256:` belongs to a format that names its algorithm inline,
//!   and the domain string already names the question.
//! - Truncation: a caller that wants twelve characters takes them from the full
//!   string, so the shortening stays visible at the projection.
//!
//! Implementation detail: the fold is used by `Fn` alone.

/// The hexadecimal spelling of the bytes, 64 characters for a SHA-256 digest.
pub fn Fn(Bytes:&[u8]) -> String {
	let mut Out = String::with_capacity(Bytes.len() * 2);

	for Each in Bytes {
		Out.push_str(&format!("{Each:02x}"));
	}

	Out
}
