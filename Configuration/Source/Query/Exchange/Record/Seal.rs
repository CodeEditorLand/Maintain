//! # Query::Exchange::Record::Seal: the content address of one record

/// The content address of one record.
pub(in crate::Query::Exchange) fn Fn<T:Serialize>(Record:&T) -> Type<String> {
	let Bytes = serde_json::to_vec(Record).map_err(Error)?;

	Ok(Digest::Type::Fn(&Bytes).Text().to_owned())
}

use serde::Serialize;
use Identity::Digest;

use ::Generator::Runtime::Error::Result::Type;
use super::super::Contract::Error::Fn as Error;
