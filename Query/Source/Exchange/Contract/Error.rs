//! # Query::Exchange::Contract::Error: a refusal reason

/// A refusal reason.
pub(in crate::Exchange) fn Fn(
	Cause: impl std::fmt::Display,
) -> RuntimeErrorEnum {
	RuntimeErrorEnum::Refused(Cause.to_string())
}

use ::Generator::Runtime::Error::RuntimeErrorEnum;
