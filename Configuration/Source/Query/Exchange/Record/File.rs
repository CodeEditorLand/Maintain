//! # Query::Exchange::Record::File: the path one content-addressed record lives at

/// The path one content-addressed record lives at.
pub(in crate::Query::Exchange) fn Fn(
	Store:&Path,

	ScopeName:&str,

	Identity:&str,
) -> Type<PathBuf> {
	match Digest::Type::Parse(Identity).is_some() {
		true => {},

		false => {
			return Err(Error("invalid immutable record identity"));
		},
	}

	Ok(Store
		.join(ScopeName)
		.join("Construction")
		.join(format!("{}.redb", Identity)))
}

use std::path::{Path, PathBuf};

use Identity::Digest;

use ::Generator::Runtime::Error::Result::Type;
use super::super::Contract::Error::Fn as Error;
