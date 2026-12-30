//! # Knowledge::Reconcile::Verify: whether a receipt's artifact still holds the bytes its attempt recorded

/// Whether a receipt's artifact still holds the bytes its attempt recorded.
pub(in crate::Knowledge::Store::Reconcile) fn Fn(
	LandRoot:&Path,

	Bytes:&[u8],
) -> Type<Verdict> {
	let Artifact = super::Field::Fn(Bytes, "Artifact")?;

	let Attempt = super::Field::Fn(Bytes, "Attempt")?;

	let Path = LandRoot.join(&Artifact);

	match std::fs::read(&Path) {
		Ok(Each) => {
			match Digest::Type::Fn(&Each).Text().to_string() == Attempt {
				true => Ok(Verdict::Match),

				false => Ok(Verdict::Drift),
			}
		},

		Err(_) => Ok(Verdict::Unreadable),
	}
}

use std::path::Path;

use Identity::Digest;
use ::Generator::Runtime::Error::Result::Type;

use super::Verdict::Enum as Verdict;
