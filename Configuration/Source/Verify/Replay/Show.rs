//! # Verify::Replay::Show: the digest of one side, or absent
//!
//! ## Contract
//!
//! - `Fn(Side) -> String`: the digest of one side, `unreadable` or `absent`.
//!
//! ## Limits
//!
//! - Reads only the bytes already read by `Fn::Fn`.

/// The digest of one side, or `absent` when the path is missing.
pub(in crate::Verify) fn Fn(
	Side:&Option<std::io::Result<Vec<u8>>>,
) -> String {
	match Side {
		Some(Ok(Bytes)) => Digest::Type::Fn(Bytes).Text().to_string(),

		Some(Err(_)) => String::from("unreadable"),

		None => String::from("absent"),
	}
}

use Identity::Digest;
