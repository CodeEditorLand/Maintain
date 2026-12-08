//! # Identity::Digest: a digest that cannot hold a non-digest
//!
//! ## What this is
//!
//! A SHA-256 digest as a value: exactly 64 lowercase hexadecimal characters,
//! constructed either by hashing bytes or by parsing text that already is one.
//!
//! ## Why it exists
//!
//! A domain used to hold its digest in a `String`, so the empty string, a
//! sentence and a 63-character truncation were all the same type as a real
//! digest. Every reader then re-checked the width by hand, and a record that
//! carried `"not-a-digest"` under `Complete` compiled and sealed. Making the
//! text impossible to hold is what moves the check from every reader to the one
//! constructor, and it makes the decoding boundary the only place a bad digest
//! can still arrive.
//!
//! ## What it refuses
//!
//! - The empty string: a digest of no characters is not a digest of no bytes.
//! - Any length but 64: a truncated key addresses nothing, and a padded one
//!   claims bytes that were never hashed.
//! - Uppercase hexadecimal: `SHA256` and `sha256` name the same bytes, and one
//!   spelling is the contract, so no comparison needs to fold case.
//! - A non-hexadecimal character: the text has to be the encoding, not a name
//!   for it.
//! - A hash of a hash: `Parse` reads a digest, `Fn` takes one; neither hashes
//!   twice, because a second pass is a different digest that looks the same
//!   length.
//!
//! Implementation detail: `Width` is used by `Parse` alone.

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use sha2::Digest as _;

/// The number of lowercase hexadecimal characters a SHA-256 digest has.
const Width:usize = 64;

/// A SHA-256 digest, spelled the one way this context spells one.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Type(String);

impl Type {
	/// The digest of these bytes: SHA-256, lowercase hexadecimal.
	pub fn Fn(Bytes:&[u8]) -> Type {
		Type(super::Hex::Fn(sha2::Sha256::digest(Bytes).as_slice()))
	}

	/// The digest this text states, or none when it is not one.
	pub fn Parse(Text:&str) -> Option<Type> {
		let Bytes = Text.as_bytes();

		let IsDigest = Bytes.len() == Width
			&& Bytes
				.iter()
				.all(|Each| matches!(Each, b'0'..=b'9' | b'a'..=b'f'));

		match IsDigest {
			true => Some(Type(Text.to_string())),

			false => None,
		}
	}

	/// The 64 lowercase hexadecimal characters.
	pub fn Text(&self) -> &str { &self.0 }
}

impl std::fmt::Display for Type {
	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter.write_str(&self.0)
	}
}

impl Serialize for Type {
	fn serialize<Each:Serializer>(
		&self,

		Serializer:Each,
	) -> Result<Each::Ok, Each::Error> {
		Serializer.serialize_str(&self.0)
	}
}

impl<'De> Deserialize<'De> for Type {
	fn deserialize<Each:Deserializer<'De>>(
		Deserializer:Each,
	) -> Result<Type, Each::Error> {
		let Text = String::deserialize(Deserializer)?;

		match Type::Parse(&Text) {
			Some(Each) => Ok(Each),

			None => {
				Err(serde::de::Error::custom(format!(
					"{Text:?} is not 64 lowercase hexadecimal characters"
				)))
			},
		}
	}
}
