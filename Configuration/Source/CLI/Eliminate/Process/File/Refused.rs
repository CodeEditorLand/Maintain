//! # CLI::Eliminate::Process::File::Refused: map a library failure into the CLI's runtime error
//!
//! ## Contract
//!
//! - `Fn(Cause:Eliminate::Contract::Error::Enum) -> Runtime::Error::Enum`: map
//!   a library failure into the CLI's runtime error.

/// Map a library failure into the CLI's runtime error.
pub(super) fn Fn(
	Cause:Eliminate::Contract::Error::Enum,
) -> crate::Runtime::Error::Enum {

	crate::Runtime::Error::Enum::Refused(Cause.to_string())
}
