//! # CLIEliminate::Process::File::Refused: map a library failure into the CLI's runtime error
//!
//! ## Contract
//!
//! - `Fn(Cause:Eliminate::Contract::Error::Enum) ->
//!   Generator::Runtime::Error::Enum`: map a library failure into the CLI's
//!   runtime error.

/// Map a library failure into the CLI's runtime error.
pub(super) fn Fn(
	Cause:Eliminate::Contract::Error::ContractErrorEnum,
) -> ::Generator::Runtime::Error::RuntimeErrorEnum {

	::Generator::Runtime::Error::RuntimeErrorEnum::Refused(Cause.to_string())
}
