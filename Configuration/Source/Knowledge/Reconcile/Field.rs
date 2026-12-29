//! # Knowledge::Reconcile::Field: one named field of a canonical record

/// One named field of a canonical record.
pub(in crate::Knowledge::Store::Reconcile) fn Fn(
	Bytes:&[u8],

	Name:&str,
) -> Type<String> {
	let Value:serde_json::Value =
		M!(Take_Ok(serde_json::from_slice(Bytes), Each, Each, {
			return Err(Enum::Refused(format!(
				"a record does not decode: {Each}"
			)));
		}));

	match Value.get(Name).and_then(|Each| Each.as_str()) {
		Some(Each) => Ok(Each.to_string()),

		None => {
			Err(Enum::Refused(format!("a record has no string field `{Name}`")))
		},
	}
}

use ::Generator::Runtime::Error::{Enum, Result::Type};
