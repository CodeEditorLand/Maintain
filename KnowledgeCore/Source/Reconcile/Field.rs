//! # Knowledge::Reconcile::Field: one named field of a canonical record

/// One named field of a canonical record.
pub(in crate::Reconcile) fn Fn(
	Bytes: &[u8],

	Name: &str,
) -> ErrorResultType<String> {
	let Value: serde_json::Value = M!(Take_Ok(
		Store::Foundation::Family::Codec::Decode(Bytes),
		Each,
		Each,
		{
			return Err(RuntimeErrorEnum::Refused(format!(
				"a record does not decode: {Each}"
			)));
		}
	));

	match Value.get(Name).and_then(|Each| Each.as_str()) {
		Some(Each) => Ok(Each.to_string()),

		None => {
			Err(RuntimeErrorEnum::Refused(format!(
				"a record has no string field `{Name}`"
			)))
		},
	}
}

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
