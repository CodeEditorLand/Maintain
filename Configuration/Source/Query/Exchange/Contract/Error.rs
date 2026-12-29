//! # Query::Exchange::Contract::Error: a refusal reason

/// A refusal reason.
pub(in crate::Query::Exchange) fn Fn(Cause:impl std::fmt::Display) -> Enum {
	Enum::Refused(Cause.to_string())
}

use ::Generator::Runtime::Error::Enum;
