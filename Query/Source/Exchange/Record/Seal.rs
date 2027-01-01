//! # Query::Exchange::Record::Seal: the content address of one record

/// The content address of one record.
pub(in crate::Exchange) fn Fn<T: Serialize>(
	Record: &T,
) -> ErrorResultType<String> {
	let Bytes = serde_json::to_vec(Record).map_err(Error)?;

	Ok(Digest::IdentityDigest::Fn(&Bytes).Text().to_owned())
}

use serde::Serialize;
use Identity::Digest;
use ::Generator::Runtime::Error::Result::ErrorResultType;

use super::super::Contract::Error::Fn as Error;
