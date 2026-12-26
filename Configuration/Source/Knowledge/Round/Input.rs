//! # Knowledge::Round::Input: the digest of the input a round would consume

/// The digest of the input a round would consume.
pub(in crate::Knowledge::Cycle::Round) fn Fn(
	Facts:Option<&Path>,
) -> Result<String, String> {

	match Facts {
		None => Ok(String::new()),

		Some(At) => {
			let Bytes =
				M!(std::fs::read(At) |> Spanned("{}: {}", At.display()))?;

			Ok(Digest::Type::Fn(&Bytes).Text().to_string())
		},
	}
}

use std::path::Path;

use Identity::Digest;
